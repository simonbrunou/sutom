use crate::dom::{document, window};
use js_sys::{Array, Function, Object, Promise, Reflect};
use sutom_game::GuessList;
use wasm_bindgen::prelude::*;
use wasm_bindgen_futures::{JsFuture, spawn_local};
use web_sys::Response;

pub fn fetch_words() {
    spawn_local(async {
        let words = download().await.ok();
        crate::update(|app| app.loaded(words));
    });
}

async fn download() -> Result<GuessList, JsValue> {
    let body = document().body().ok_or("missing body")?;
    let url = body
        .get_attribute("data-dictionary")
        .ok_or("missing dictionary URL")?;
    let bytes = body
        .get_attribute("data-dictionary-bytes")
        .ok_or("missing dictionary length")?;
    let response: Response = settled(invoke(&window(), "fetch", &url.into()))
        .await?
        .dyn_into()?;
    if !response.ok() {
        return Err("dictionary request failed".into());
    }
    let text = JsFuture::from(response.text()?)
        .await?
        .as_string()
        .ok_or("missing dictionary")?;
    if text.len().to_string() != bytes {
        return Err("incomplete dictionary".into());
    }
    GuessList::parse(&text).ok_or_else(|| "empty dictionary".into())
}

// Browser methods can be missing or throw before returning a promise.
fn invoke(target: &JsValue, name: &str, arg: &JsValue) -> Result<JsValue, JsValue> {
    let method = Reflect::get(target, &name.into())?.dyn_into::<Function>()?;
    method.call1(target, arg)
}

pub fn vibrate(durations: &[u32]) {
    let pattern: JsValue = match durations {
        [ms] => (*ms).into(),
        _ => durations
            .iter()
            .copied()
            .map(JsValue::from)
            .collect::<Array>()
            .into(),
    };
    let _ = invoke(&window().navigator(), "vibrate", &pattern);
}

pub fn share(request: crate::ShareRequest) {
    let crate::ShareRequest { generation, text } = request;
    let navigator = window().navigator();
    let data = Object::new();
    // Call share in the click handler while the browser grants user activation.
    let native = Reflect::set(&data, &"text".into(), &JsValue::from_str(&text))
        .and_then(|_| invoke(&navigator, "share", &data));
    spawn_local(async move {
        let Err(error) = settled(native).await else {
            return;
        };
        let still_current = || crate::update(|app| app.refresh_and_check_puzzle(generation));
        if Reflect::get(&error, &"name".into())
            .ok()
            .is_some_and(|name| name == "AbortError")
            || !still_current()
        {
            return;
        }
        let copy = Reflect::get(&navigator, &"clipboard".into())
            .and_then(|clipboard| invoke(&clipboard, "writeText", &JsValue::from_str(&text)));
        let copied = settled(copy).await.is_ok();
        if !still_current() {
            return;
        }
        if copied {
            crate::update(|app| {
                app.toast("Copié dans le presse-papier", crate::Toast::Success, 2000)
            });
        } else {
            let _ = window().prompt_with_message_and_default("Copiez ce texte :", &text);
        }
    });
}

async fn settled(call: Result<JsValue, JsValue>) -> Result<JsValue, JsValue> {
    JsFuture::from(Promise::resolve(&call?)).await
}
