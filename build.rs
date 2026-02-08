use std::env;
use std::path::Path;

fn main() {
    let manifest_dir = env::var("CARGO_MANIFEST_DIR").unwrap();
    let site_dir = Path::new(&manifest_dir).join("site");
    let dist_dir = site_dir.join("dist");

    println!("cargo:rerun-if-changed=site/bamboo.toml");
    println!("cargo:rerun-if-changed=site/content");
    println!("cargo:rerun-if-changed=site/static");
    println!("cargo:rerun-if-changed=site/data");
    println!("cargo:rerun-if-changed=site/templates");

    if !site_dir.exists() {
        panic!("site directory not found at {:?}", site_dir);
    }

    bamboo_ssg::clean_output_dir(&dist_dir).expect("Failed to clean output directory");

    let mut builder = bamboo_ssg::SiteBuilder::new(&site_dir);
    let site = builder.build().expect("Failed to build bamboo site");

    let theme = bamboo_ssg::ThemeEngine::new("default").expect("Failed to load default theme");
    theme
        .render_site(&site, &dist_dir)
        .expect("Failed to render bamboo site");
}
