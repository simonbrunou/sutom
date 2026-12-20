use crate::dom::{attr, by_id, document, show, window};
use crate::storage;
use wasm_bindgen::UnwrapThrowExt;
use web_sys::Element;

fn dark(root: &Element) -> bool {
    match root.get_attribute("data-theme").as_deref() {
        Some("light") => false,
        Some("dark") => true,
        _ => root.class_list().contains("system-dark"),
    }
}

pub fn system_changed(prefers_dark: bool) {
    let root = document().document_element().unwrap_throw();
    root.class_list()
        .toggle_with_force("system-dark", prefers_dark)
        .unwrap_throw();
    sync(&root);
}

pub fn toggle() {
    let root = document().document_element().unwrap_throw();
    let choice = if dark(&root) { "light" } else { "dark" };
    attr(&root, "data-theme", choice);
    sync(&root);
    storage::write(storage::THEME, choice);
}

fn sync(root: &Element) {
    let dark = dark(root);
    show("sun", dark);
    show("moon", !dark);
    let button = by_id("theme");
    let label = if dark {
        "Passer au thème clair"
    } else {
        "Passer au thème sombre"
    };
    attr(&button, "title", label);
    attr(&button, "aria-label", label);
    let color = window()
        .get_computed_style(root)
        .unwrap_throw()
        .unwrap_throw()
        .get_property_value("--canvas")
        .unwrap_throw();
    let meta = document()
        .query_selector("meta[name=theme-color]")
        .unwrap_throw()
        .unwrap_throw();
    attr(&meta, "content", color.trim());
}
