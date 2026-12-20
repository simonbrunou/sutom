use wasm_bindgen::UnwrapThrowExt;
use web_sys::{Document, Element, Window};

pub fn window() -> Window {
    web_sys::window().expect_throw("Sutom needs a browser window")
}

pub fn document() -> Document {
    window().document().unwrap_throw()
}

pub fn by_id(id: &str) -> Element {
    document()
        .get_element_by_id(id)
        .unwrap_or_else(|| wasm_bindgen::throw_str(&format!("site/index.html is missing #{id}")))
}

pub fn child(parent: &Element, tag: &str, class: &str) -> Element {
    let element = document().create_element(tag).unwrap_throw();
    if !class.is_empty() {
        element.set_class_name(class);
    }
    parent.append_child(&element).unwrap_throw();
    element
}

pub fn attr(element: &Element, name: &str, value: &str) {
    if element.get_attribute(name).as_deref() != Some(value) {
        element.set_attribute(name, value).unwrap_throw();
    }
}

pub fn show(id: &str, visible: bool) {
    by_id(id)
        .toggle_attribute_with_force("hidden", !visible)
        .unwrap_throw();
}

pub fn text(element: &Element, value: &str) {
    if element.text_content().as_deref() != Some(value) {
        element.set_text_content(Some(value));
    }
}
