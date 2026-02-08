fn preprocess_site(site_source: &Path, staging_dir: &Path) {
    if staging_dir.exists() {
        fs::remove_dir_all(staging_dir).expect("Failed to clean staging directory");
    }
    fs::create_dir_all(staging_dir).expect("Failed to create staging directory");

    let dirs_to_copy = ["content", "templates", "static", "data"];
    for dir_name in &dirs_to_copy {
        let source = site_source.join(dir_name);
        if source.exists() {
            copy_dir_recursive(&source, &staging_dir.join(dir_name));
        }
    }

    let bamboo_toml = site_source.join("bamboo.toml");
    if bamboo_toml.exists() {
        fs::copy(&bamboo_toml, staging_dir.join("bamboo.toml"))
            .expect("Failed to copy bamboo.toml");
    }

    let content_dir = staging_dir.join("content");
    if content_dir.exists() {
        walk_and_preprocess(&content_dir);
    }
}

fn copy_dir_recursive(source: &Path, destination: &Path) {
    fs::create_dir_all(destination).expect("Failed to create directory");
    for entry in fs::read_dir(source).expect("Failed to read directory") {
        let entry = entry.expect("Failed to read directory entry");
        let file_type = entry.file_type().expect("Failed to get file type");
        let dest_path = destination.join(entry.file_name());
        if file_type.is_dir() {
            copy_dir_recursive(&entry.path(), &dest_path);
        } else {
            fs::copy(entry.path(), &dest_path).expect("Failed to copy file");
        }
    }
}

fn walk_and_preprocess(directory: &Path) {
    for entry in fs::read_dir(directory).expect("Failed to read content directory") {
        let entry = entry.expect("Failed to read directory entry");
        let path = entry.path();
        if path.is_dir() {
            walk_and_preprocess(&path);
        } else if path.extension().and_then(|extension| extension.to_str()) == Some("md") {
            let content = fs::read_to_string(&path).expect("Failed to read markdown file");
            if has_slideshow_template(&content) {
                let processed = preprocess_slideshow_markdown(&content);
                fs::write(&path, processed).expect("Failed to write processed markdown");
            }
        }
    }
}

fn has_slideshow_template(content: &str) -> bool {
    let Some(frontmatter) = extract_toml_frontmatter(content) else {
        return false;
    };
    frontmatter.contains("template") && frontmatter.contains("slideshow.html")
}

fn extract_toml_frontmatter(content: &str) -> Option<&str> {
    let trimmed = content.trim_start();
    if !trimmed.starts_with("+++") {
        return None;
    }
    let after_opening = &trimmed[3..];
    let closing_position = after_opening.find("+++")?;
    Some(&after_opening[..closing_position])
}

fn preprocess_slideshow_markdown(content: &str) -> String {
    let trimmed = content.trim_start();
    let after_opening = &trimmed[3..];
    let closing_position = after_opening
        .find("+++")
        .expect("Missing closing +++ in frontmatter");
    let frontmatter = &trimmed[..3 + closing_position + 3];
    let body = &trimmed[3 + closing_position + 3..];

    let slides = split_slides(body);
    let mut output = String::from(frontmatter);
    output.push('\n');

    for slide_source in &slides {
        let trimmed_slide = slide_source.trim();
        if trimmed_slide.is_empty() {
            continue;
        }

        let (slide_content, notes) = extract_notes(trimmed_slide);
        let rendered_content = bamboo_ssg::parse_markdown(&slide_content).html;

        output.push_str("\n<section class=\"slide\">\n");
        output.push_str(&rendered_content);

        if let Some(notes_text) = notes {
            let rendered_notes = bamboo_ssg::parse_markdown(&notes_text).html;
            output.push_str("<aside class=\"notes\">\n");
            output.push_str(&rendered_notes);
            output.push_str("</aside>\n");
        }

        output.push_str("</section>\n");
    }

    output
}

fn split_slides(body: &str) -> Vec<String> {
    let mut sections = Vec::new();
    let mut current_section = String::new();
    let mut in_code_fence = false;

    for line in body.lines() {
        let trimmed = line.trim();

        if trimmed.starts_with("```") {
            in_code_fence = !in_code_fence;
        }

        if !in_code_fence && trimmed == "---" {
            sections.push(std::mem::take(&mut current_section));
        } else {
            current_section.push_str(line);
            current_section.push('\n');
        }
    }

    if !current_section.trim().is_empty() {
        sections.push(current_section);
    }

    sections
}

fn extract_notes(slide_content: &str) -> (String, Option<String>) {
    let mut content_lines = Vec::new();
    let mut notes_lines = Vec::new();
    let mut in_notes = false;
    let mut in_code_fence = false;

    for line in slide_content.lines() {
        let trimmed = line.trim();

        if trimmed.starts_with("```") {
            in_code_fence = !in_code_fence;
        }

        if !in_code_fence && trimmed == ":::notes" {
            in_notes = true;
            continue;
        }

        if !in_code_fence && in_notes && trimmed == ":::" {
            in_notes = false;
            continue;
        }

        if in_notes {
            notes_lines.push(line);
        } else {
            content_lines.push(line);
        }
    }

    let content = content_lines.join("\n");
    let notes = if notes_lines.is_empty() {
        None
    } else {
        Some(notes_lines.join("\n"))
    };

    (content, notes)
}
