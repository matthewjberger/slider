use std::env;
use std::fs;
use std::path::Path;

include!("shared/preprocessor.rs");

fn main() {
    let manifest_dir = env::var("CARGO_MANIFEST_DIR").unwrap();
    let site_dir = Path::new(&manifest_dir).join("site");
    let out_dir = env::var("OUT_DIR").unwrap();
    let staging_dir = Path::new(&out_dir).join("site_staging");
    let dist_dir = site_dir.join("dist");

    println!("cargo:rerun-if-changed=site/bamboo.toml");
    println!("cargo:rerun-if-changed=site/content");
    println!("cargo:rerun-if-changed=site/static");
    println!("cargo:rerun-if-changed=site/data");
    println!("cargo:rerun-if-changed=site/templates");
    println!("cargo:rerun-if-changed=shared/preprocessor.rs");

    if !site_dir.exists() {
        panic!("site directory not found at {:?}", site_dir);
    }

    preprocess_site(&site_dir, &staging_dir);

    bamboo_ssg::clean_output_dir(&dist_dir).expect("Failed to clean output directory");

    let mut builder = bamboo_ssg::SiteBuilder::new(&staging_dir);
    let site = builder.build().expect("Failed to build bamboo site");

    let theme = bamboo_ssg::ThemeEngine::new_with_overrides("default", &staging_dir)
        .expect("Failed to load theme with overrides");
    theme
        .render_site(&site, &dist_dir)
        .expect("Failed to render bamboo site");
}
