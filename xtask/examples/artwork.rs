//! Render into a disposable directory. Compare before updating the tracked PNGs.
use anyhow::Result;
use base64::{Engine, engine::general_purpose::STANDARD};
use serde_json::json;
use std::fs;
use xtask::browser::Page;

fn main() -> Result<()> {
    let svg = fs::read_to_string("static/favicon.svg")?;
    let font = fs::read("site/fonts/dm-sans-latin-wght-normal.woff2")?;
    let card = include_str!("../../site/social.html").replace("@FONT@", &STANDARD.encode(font));
    let mut page = Page::blank();
    let frame = page.call("Page.getFrameTree", json!({}))["frameTree"]["frame"]["id"].clone();
    page.call(
        "Emulation.setDefaultBackgroundColorOverride",
        json!({"color":{"r":0,"g":0,"b":0,"a":0}}),
    );
    fs::create_dir_all("target/artwork")?;
    for (name, html, width, height) in [
        ("favicon-512", &svg, 512, 512),
        ("apple-touch-icon", &svg, 180, 180),
        ("og-image", &card, 1200, 630),
    ] {
        page.viewport(width, height);
        let document = format!(
            "<!doctype html><style>body{{margin:0;height:100vh}}svg{{display:block}}</style>{html}"
        );
        page.call(
            "Page.setDocumentContent",
            json!({"frameId":frame,"html":document}),
        );
        page.eval("document.fonts.ready.then(()=>true)");
        let path = format!("target/artwork/{name}.png");
        fs::write(&path, page.png())?;
        println!("{path}");
    }
    Ok(())
}
