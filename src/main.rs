#![windows_subsystem = "windows"]

#[cfg(not(feature = "dev"))]
use std::thread;

#[cfg(not(feature = "dev"))]
use include_dir::{Dir, include_dir};
use nightshade::prelude::*;
use nightshade::webview::WebviewContext;
use serde::{Deserialize, Serialize};
#[cfg(not(feature = "dev"))]
use tiny_http::{Header, Response, Server};

#[cfg(feature = "dev")]
mod dev;

#[cfg(not(feature = "dev"))]
static DIST: Dir = include_dir!("$CARGO_MANIFEST_DIR/site/dist");

#[derive(Clone, Serialize, Deserialize)]
pub enum FrontendCommand {}

#[derive(Clone, Serialize, Deserialize)]
pub enum BackendEvent {}

#[cfg(not(feature = "dev"))]
fn serve_static_site(dir: &'static Dir<'static>) -> u16 {
    let server = Server::http("127.0.0.1:0").expect("server");
    let port = server.server_addr().to_ip().unwrap().port();
    thread::spawn(move || {
        for request in server.incoming_requests() {
            let raw_url = request.url();
            let url = raw_url.split('?').next().unwrap_or(raw_url);
            let path = url.trim_start_matches('/');

            let file = if path.is_empty() {
                dir.get_file("index.html")
            } else {
                dir.get_file(path)
                    .or_else(|| dir.get_file(format!("{path}/index.html")))
                    .or_else(|| dir.get_file(format!("{path}index.html")))
            };

            let file = match file {
                Some(file) => file,
                None => {
                    let _ =
                        request.respond(Response::from_string("Not Found").with_status_code(404));
                    continue;
                }
            };

            let resolved_path = file.path().to_string_lossy();
            let mime = resolve_mime(&resolved_path);

            let _ = request.respond(
                Response::from_data(file.contents())
                    .with_header(Header::from_bytes("Content-Type", mime).unwrap()),
            );
        }
    });
    port
}

pub(crate) fn resolve_mime(path: &str) -> &'static str {
    match path.rsplit('.').next() {
        Some("html") => "text/html",
        Some("js") => "application/javascript",
        Some("css") => "text/css",
        Some("json") => "application/json",
        Some("xml") => "application/xml",
        Some("svg") => "image/svg+xml",
        Some("png") => "image/png",
        Some("jpg" | "jpeg") => "image/jpeg",
        Some("gif") => "image/gif",
        Some("webp") => "image/webp",
        Some("ico") => "image/x-icon",
        Some("woff") => "font/woff",
        Some("woff2") => "font/woff2",
        Some("ttf") => "font/ttf",
        _ => "application/octet-stream",
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    #[cfg(not(feature = "dev"))]
    let port = serve_static_site(&DIST);

    #[cfg(feature = "dev")]
    let port = dev::serve_dev_site();

    launch(App {
        port,
        ctx: WebviewContext::default(),
    })?;
    Ok(())
}

struct App {
    port: u16,
    ctx: WebviewContext<FrontendCommand, BackendEvent>,
}

impl State for App {
    fn title(&self) -> &str {
        "Slider"
    }

    fn initialize(&mut self, world: &mut World) {
        world.resources.user_interface.enabled = true;
    }

    fn ui(&mut self, world: &mut World, ctx: &egui::Context) {
        egui::CentralPanel::default()
            .frame(egui::Frame::NONE)
            .show(ctx, |ui| {
                if let Some(handle) = &world.resources.window.handle {
                    self.ctx.ensure_webview(
                        handle.clone(),
                        self.port,
                        ui.available_rect_before_wrap(),
                    );
                    handle.request_redraw();
                }
            });
    }
}
