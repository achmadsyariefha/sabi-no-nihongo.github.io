//! The offline word, kanji and example lists: fetched on first use, then kept for the
//! session.
//!
//! `index.html` names the files in `<meta name="sabi-dict">` and
//! `<meta name="sabi-kanji">`. After the first fetch the service worker keeps
//! them, so lookup also works offline. The kanji list is extra: if it can't
//! be loaded, words are still found, just without kanji details.
//!
//! Example sentences (`<meta name="sabi-examples">`, about 1.5 MB) are
//! fetched separately, the first time someone opens a word's examples.
//! JLPT levels (`<meta name="sabi-jlpt">`, about 70 KB) load in the
//! background when the app starts, since saved words show them too.

use std::cell::RefCell;
use std::rc::Rc;

use leptos::prelude::*;
use sabi_core::dict::Dictionary;
use sabi_core::examples::ExampleList;
use sabi_core::jlpt::JlptList;
use sabi_core::kanji::KanjiList;
use wasm_bindgen::{JsCast, JsValue};
use wasm_bindgen_futures::JsFuture;
use web_sys::Response;

thread_local! {
    static LOADED: RefCell<Option<Rc<Dictionary>>> = const { RefCell::new(None) };
    static KANJI: RefCell<Option<Rc<KanjiList>>> = const { RefCell::new(None) };
    static EXAMPLES: RefCell<Option<Rc<ExampleList>>> = const { RefCell::new(None) };
}

/// The example sentences if they have been loaded.
pub fn examples() -> Option<Rc<ExampleList>> {
    EXAMPLES.with(|e| e.borrow().clone())
}

/// Loads the example sentences, or returns them if loaded already.
pub async fn load_examples() -> Result<Rc<ExampleList>, String> {
    if let Some(list) = examples() {
        return Ok(list);
    }
    let href = meta("sabi-examples").ok_or("This build has no example sentences.")?;
    let text = fetch_text(&href).await.map_err(|_| "Couldn't load the example sentences. Check your connection.".to_owned())?;
    let list = Rc::new(ExampleList::parse(&text)?);
    EXAMPLES.with(|e| *e.borrow_mut() = Some(list.clone()));
    Ok(list)
}

/// Loads the JLPT levels. `None` if this build has none or loading failed
/// (levels are extra: everything works without them).
pub async fn load_jlpt() -> Option<std::sync::Arc<JlptList>> {
    let href = meta("sabi-jlpt")?;
    match fetch_text(&href).await.map_err(|e| format!("{e:?}")).and_then(|t| JlptList::parse(&t)) {
        Ok(list) => Some(std::sync::Arc::new(list)),
        Err(err) => {
            leptos::logging::warn!("JLPT levels not loaded: {err}");
            None
        }
    }
}

/// The word list if it has been loaded already.
pub fn loaded() -> Option<Rc<Dictionary>> {
    LOADED.with(|d| d.borrow().clone())
}

/// The kanji list if it has been loaded.
pub fn kanji() -> Option<Rc<KanjiList>> {
    KANJI.with(|k| k.borrow().clone())
}

fn meta(name: &str) -> Option<String> {
    document()
        .query_selector(&format!("meta[name='{name}']"))
        .ok()
        .flatten()
        .and_then(|m| m.get_attribute("content"))
        .filter(|h| !h.is_empty())
}

/// Loads the word list (and the kanji list beside it), or returns the word
/// list already loaded.
pub async fn load() -> Result<Rc<Dictionary>, String> {
    if let Some(dict) = loaded() {
        return Ok(dict);
    }
    let href = meta("sabi-dict").ok_or("This build has no dictionary.")?;
    // Start both downloads before waiting on either.
    let words = fetch_text(&href);
    let kanji_list = meta("sabi-kanji").filter(|_| kanji().is_none()).map(|h| fetch_text(&h));

    let text = words.await.map_err(|_| "Couldn't load the dictionary. Check your connection.".to_owned())?;
    let dict = Rc::new(Dictionary::parse(&text)?);
    LOADED.with(|d| *d.borrow_mut() = Some(dict.clone()));

    if let Some(kanji_list) = kanji_list {
        match kanji_list.await.map_err(|e| format!("{e:?}")).and_then(|t| KanjiList::parse(&t)) {
            Ok(list) => KANJI.with(|k| *k.borrow_mut() = Some(Rc::new(list))),
            Err(err) => leptos::logging::warn!("kanji list not loaded: {err}"),
        }
    }
    Ok(dict)
}

/// GETs a path relative to the page's `<base>`. The request starts at once;
/// the returned future waits for the text.
fn fetch_text(href: &str) -> impl std::future::Future<Output = Result<String, JsValue>> + use<> {
    let started = window().fetch_with_str(href);
    async move {
        let response: Response = JsFuture::from(started).await?.dyn_into()?;
        if !response.ok() {
            return Err(JsValue::from_str(&format!("HTTP {}", response.status())));
        }
        JsFuture::from(response.text()?).await?.as_string().ok_or_else(|| "not text".into())
    }
}
