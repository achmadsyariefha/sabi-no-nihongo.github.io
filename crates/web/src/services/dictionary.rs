//! The offline word list: fetched on first use, then kept for the session.
//!
//! `index.html` names the file in `<meta name="sabi-dict">`. After the first
//! fetch the service worker keeps it, so lookup also works offline.

use std::cell::RefCell;
use std::rc::Rc;

use leptos::prelude::*;
use sabi_core::dict::Dictionary;
use wasm_bindgen::{JsCast, JsValue};
use wasm_bindgen_futures::JsFuture;
use web_sys::Response;

thread_local! {
    static LOADED: RefCell<Option<Rc<Dictionary>>> = const { RefCell::new(None) };
}

/// The word list if it has been loaded already.
pub fn loaded() -> Option<Rc<Dictionary>> {
    LOADED.with(|d| d.borrow().clone())
}

/// Loads the word list, or returns the one already loaded.
pub async fn load() -> Result<Rc<Dictionary>, String> {
    if let Some(dict) = loaded() {
        return Ok(dict);
    }
    let href = document()
        .query_selector("meta[name='sabi-dict']")
        .ok()
        .flatten()
        .and_then(|m| m.get_attribute("content"))
        .filter(|h| !h.is_empty())
        .ok_or("This build has no dictionary.")?;
    let text = fetch_text(&href).await.map_err(|_| "Couldn't load the dictionary. Check your connection.".to_owned())?;
    let dict = Rc::new(Dictionary::parse(&text)?);
    LOADED.with(|d| *d.borrow_mut() = Some(dict.clone()));
    Ok(dict)
}

/// GETs a path relative to the page's `<base>`.
async fn fetch_text(href: &str) -> Result<String, JsValue> {
    let response: Response = JsFuture::from(window().fetch_with_str(href)).await?.dyn_into()?;
    if !response.ok() {
        return Err(JsValue::from_str(&format!("HTTP {}", response.status())));
    }
    JsFuture::from(response.text()?).await?.as_string().ok_or_else(|| "not text".into())
}
