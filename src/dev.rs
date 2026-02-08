use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::thread;
use std::time::{Duration, Instant};

use notify::{RecursiveMode, Watcher};
use tiny_http::{Header, Response, Server};

include!("../shared/preprocessor.rs");

fn rebuild_site(site_dir: &Path, dist_dir: &Path) {
    let staging_dir = dist_dir.parent().unwrap().join("dev_staging");

    preprocess_site(site_dir, &staging_dir);

    if dist_dir.exists() {
        let _ = fs::remove_dir_all(dist_dir);
    }
    fs::create_dir_all(dist_dir).expect("Failed to create dist directory");

    let mut builder = bamboo_ssg::SiteBuilder::new(&staging_dir);
    let site = builder.build().expect("Failed to build bamboo site");

    let theme = bamboo_ssg::ThemeEngine::new_with_overrides("default", &staging_dir)
        .expect("Failed to load theme with overrides");
    theme
        .render_site(&site, dist_dir)
        .expect("Failed to render bamboo site");
}

const RELOAD_SCRIPT: &str = r#"<script>(function(){var v=null;setInterval(function(){fetch('/dev/version').then(function(r){return r.json()}).then(function(d){if(v!==null&&d.version!==v)location.reload();v=d.version}).catch(function(){})},500)})()</script>"#;

pub fn serve_dev_site() -> u16 {
    let manifest_dir = env::var("CARGO_MANIFEST_DIR").unwrap();
    let site_dir = PathBuf::from(&manifest_dir).join("site");
    let dist_dir = site_dir.join("dist");

    rebuild_site(&site_dir, &dist_dir);

    let version = Arc::new(AtomicU64::new(1));

    let watcher_version = Arc::clone(&version);
    let watcher_site_dir = site_dir.clone();
    let watcher_dist_dir = dist_dir.clone();
    thread::spawn(move || {
        let (sender, receiver) = std::sync::mpsc::channel();
        let mut watcher =
            notify::recommended_watcher(sender).expect("Failed to create file watcher");

        let content_dir = watcher_site_dir.join("content");
        let templates_dir = watcher_site_dir.join("templates");
        let bamboo_toml = watcher_site_dir.join("bamboo.toml");

        if content_dir.exists() {
            watcher
                .watch(&content_dir, RecursiveMode::Recursive)
                .expect("Failed to watch content directory");
        }
        if templates_dir.exists() {
            watcher
                .watch(&templates_dir, RecursiveMode::Recursive)
                .expect("Failed to watch templates directory");
        }
        if bamboo_toml.exists() {
            watcher
                .watch(&bamboo_toml, RecursiveMode::NonRecursive)
                .expect("Failed to watch bamboo.toml");
        }

        let mut last_rebuild = Instant::now();
        let debounce_duration = Duration::from_millis(300);

        loop {
            match receiver.recv_timeout(Duration::from_millis(100)) {
                Ok(Ok(_event)) => {
                    while receiver.try_recv().is_ok() {}

                    if last_rebuild.elapsed() >= debounce_duration {
                        rebuild_site(&watcher_site_dir, &watcher_dist_dir);
                        watcher_version.fetch_add(1, Ordering::Relaxed);
                        last_rebuild = Instant::now();
                    }
                }
                Ok(Err(_)) => {}
                Err(std::sync::mpsc::RecvTimeoutError::Timeout) => {}
                Err(std::sync::mpsc::RecvTimeoutError::Disconnected) => break,
            }
        }
    });

    let server = Server::http("127.0.0.1:0").expect("server");
    let port = server.server_addr().to_ip().unwrap().port();
    let server_version = Arc::clone(&version);
    let server_dist_dir = dist_dir;

    thread::spawn(move || {
        for request in server.incoming_requests() {
            let raw_url = request.url();
            let url = raw_url.split('?').next().unwrap_or(raw_url);
            let path = url.trim_start_matches('/');

            if path == "dev/version" {
                let current_version = server_version.load(Ordering::Relaxed);
                let body = format!(r#"{{"version":{current_version}}}"#);
                let _ =
                    request.respond(Response::from_string(body).with_header(
                        Header::from_bytes("Content-Type", "application/json").unwrap(),
                    ));
                continue;
            }

            let file_path = if path.is_empty() {
                server_dist_dir.join("index.html")
            } else {
                let direct = server_dist_dir.join(path);
                if direct.is_file() {
                    direct
                } else {
                    let with_index = server_dist_dir.join(path).join("index.html");
                    if with_index.is_file() {
                        with_index
                    } else {
                        direct
                    }
                }
            };

            if !file_path.is_file() {
                let _ = request.respond(Response::from_string("Not Found").with_status_code(404));
                continue;
            }

            let contents = match fs::read(&file_path) {
                Ok(contents) => contents,
                Err(_) => {
                    let _ =
                        request.respond(Response::from_string("Read Error").with_status_code(500));
                    continue;
                }
            };

            let path_str = file_path.to_string_lossy();
            let mime = crate::resolve_mime(&path_str);

            if mime == "text/html" {
                let html = String::from_utf8_lossy(&contents);
                let injected = html.replace("</body>", &format!("{RELOAD_SCRIPT}</body>"));
                let _ = request.respond(
                    Response::from_string(injected)
                        .with_header(Header::from_bytes("Content-Type", "text/html").unwrap()),
                );
            } else {
                let _ = request.respond(
                    Response::from_data(contents)
                        .with_header(Header::from_bytes("Content-Type", mime).unwrap()),
                );
            }
        }
    });

    port
}
