//! Loopback server shared by the preview command and browser tests.

use anyhow::{Result, anyhow};
use std::fs;
use std::io::Cursor;
use std::net::Ipv4Addr;
use std::path::{Component, Path, PathBuf};
use tiny_http::{Header, Response, Server};

pub struct Preview {
    server: Server,
    base: String,
    dir: PathBuf,
}

impl Preview {
    pub fn new() -> Result<Self> {
        let server = Server::http((Ipv4Addr::LOCALHOST, 0)).map_err(|e| anyhow!(e))?;
        Ok(Self {
            server,
            base: std::env::var("BASE_PATH").unwrap_or_default(),
            dir: Path::new(env!("CARGO_MANIFEST_DIR"))
                .parent()
                .unwrap()
                .join("build"),
        })
    }

    pub fn url(&self) -> String {
        format!("http://{}{}/", self.server.server_addr(), self.base)
    }

    pub fn serve(&self) {
        for request in self.server.incoming_requests() {
            let response = self.response(request.url());
            if let Err(error) = request.respond(response) {
                eprintln!("preview: {error}");
            }
        }
    }

    fn response(&self, url: &str) -> Response<Cursor<Vec<u8>>> {
        let path = url.split('?').next().unwrap_or_default();
        let file = local_file(&self.base, path);
        let (body, status, mime) =
            match file.and_then(|f| fs::read(self.dir.join(f)).ok().map(|b| (f, b))) {
                Some((file, bytes)) => (bytes, 200, content_type(file)),
                None => (
                    fs::read(self.dir.join("404.html")).unwrap_or_default(),
                    404,
                    "text/html",
                ),
            };
        Response::from_data(body)
            .with_status_code(status)
            .with_header(Header::from_bytes("Content-Type", mime).unwrap())
            .with_header(Header::from_bytes("Cache-Control", "no-store").unwrap())
    }
}

fn local_file<'a>(base: &str, path: &'a str) -> Option<&'a str> {
    let relative = path.strip_prefix(base)?.strip_prefix('/')?;
    if relative.is_empty() {
        return Some("index.html");
    }
    Path::new(relative)
        .components()
        .all(|c| matches!(c, Component::Normal(_)))
        .then_some(relative)
}

fn content_type(file: &str) -> &'static str {
    match file.rsplit('.').next() {
        Some("wasm") => "application/wasm",
        Some("js") => "text/javascript",
        Some("css") => "text/css",
        Some("html") => "text/html; charset=utf-8",
        Some("svg") => "image/svg+xml",
        Some("png") => "image/png",
        Some("woff2") => "font/woff2",
        _ => "text/plain; charset=utf-8",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_files_under_the_configured_path_are_served() {
        assert_eq!(local_file("", "/"), Some("index.html"));
        assert_eq!(local_file("/jeu", "/jeu/logo.svg"), Some("logo.svg"));
        for path in ["/jeu2/", "/jeu//file", "/jeu/../Cargo.lock", "/favicon.svg"] {
            assert_eq!(local_file("/jeu", path), None, "{path}");
        }
    }
}

#[cfg(feature = "browser")]
pub mod browser;
