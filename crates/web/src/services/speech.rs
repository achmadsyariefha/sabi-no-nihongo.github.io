//! Japanese text-to-speech through the browser's Web Speech API.
//!
//! The voice and speed come from the settings (Phase 16): the app calls
//! [`configure`] whenever they change. Voices are installed on the device,
//! so the list differs between browsers and some have none.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use leptos::prelude::window;
use wasm_bindgen::JsCast;
use wasm_bindgen::closure::Closure;
use web_sys::{SpeechSynthesisUtterance, SpeechSynthesisVoice};

thread_local! {
    static VOICE: RefCell<Option<String>> = const { RefCell::new(None) };
    static RATE: Cell<f32> = const { Cell::new(0.9) };
}

pub fn is_supported() -> bool {
    window().speech_synthesis().is_ok()
}

/// Sets the voice (by name; `None` for the first Japanese one) and speed.
pub fn configure(voice: Option<String>, rate: f32) {
    VOICE.with(|v| *v.borrow_mut() = voice);
    RATE.with(|r| r.set(rate));
}

fn japanese(v: &SpeechSynthesisVoice) -> bool {
    let lang = v.lang().replace('_', "-").to_ascii_lowercase();
    lang == "ja" || lang.starts_with("ja-")
}

fn all_japanese() -> Vec<SpeechSynthesisVoice> {
    let Ok(synth) = window().speech_synthesis() else { return Vec::new() };
    synth.get_voices().iter().filter_map(|v| v.dyn_into::<SpeechSynthesisVoice>().ok()).filter(japanese).collect()
}

/// Names of the Japanese voices on this device. Some browsers fill the
/// list only after a moment; see [`on_voices_changed`].
pub fn japanese_voices() -> Vec<String> {
    let mut names: Vec<String> = all_japanese().iter().map(SpeechSynthesisVoice::name).collect();
    names.dedup();
    names
}

/// Runs `f` whenever the browser's voice list changes.
pub fn on_voices_changed(f: impl Fn() + 'static) {
    if let Ok(synth) = window().speech_synthesis() {
        let cb = Closure::<dyn Fn()>::new(f).into_js_value();
        let _ = synth.add_event_listener_with_callback("voiceschanged", cb.unchecked_ref());
    }
}

/// Stops anything being spoken.
pub fn stop() {
    if let Ok(synth) = window().speech_synthesis() {
        synth.cancel();
    }
}

/// Speaks `text` in Japanese with the chosen voice and speed. `on_end`
/// runs once when speech finishes, fails, or isn't available.
pub fn speak(text: &str, on_end: impl FnOnce() + 'static) {
    speak_at(text, RATE.with(Cell::get), on_end);
}

fn speak_at(text: &str, rate: f32, on_end: impl FnOnce() + 'static) {
    type Once = Option<Box<dyn FnOnce()>>;
    let done: Rc<Cell<Once>> = Rc::new(Cell::new(Some(Box::new(on_end))));
    let finish = {
        let done = done.clone();
        move || {
            if let Some(f) = done.take() {
                f();
            }
        }
    };

    let Ok(synth) = window().speech_synthesis() else {
        return finish();
    };
    let Ok(utterance) = SpeechSynthesisUtterance::new_with_text(text) else {
        return finish();
    };
    utterance.set_lang("ja-JP");
    utterance.set_rate(rate);

    let wanted = VOICE.with(|v| v.borrow().clone());
    let voices = all_japanese();
    let voice = wanted
        .and_then(|name| voices.iter().find(|v| v.name() == name).cloned())
        .or_else(|| voices.into_iter().next());
    if let Some(voice) = voice {
        utterance.set_voice(Some(&voice));
    }

    let on_end_cb = Closure::<dyn FnMut()>::new(finish.clone()).into_js_value();
    let on_error_cb = Closure::<dyn FnMut()>::new(finish).into_js_value();
    utterance.set_onend(Some(on_end_cb.unchecked_ref()));
    utterance.set_onerror(Some(on_error_cb.unchecked_ref()));

    synth.cancel();
    synth.speak(&utterance);
}

/// Speaks `text` without waiting for the end.
pub fn say(text: &str) {
    speak(text, || {});
}

/// Speaks `text` well below the chosen speed, to catch every sound.
pub fn say_slowly(text: &str) {
    speak_at(text, RATE.with(Cell::get) * 0.6, || {});
}
