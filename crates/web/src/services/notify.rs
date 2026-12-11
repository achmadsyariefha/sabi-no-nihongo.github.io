//! Browser notifications (Phase 18).
//!
//! Shown through the service worker when there is one (phones require it,
//! and a click there opens or focuses the app; see `public/sw.js`),
//! otherwise straight from the page.

use wasm_bindgen::{JsCast, JsValue, closure::Closure};
use wasm_bindgen_futures::JsFuture;
use web_sys::{Notification, NotificationOptions, NotificationPermission, ServiceWorkerRegistration};

use crate::services::base::app_href;

const TAG: &str = "sabi-reminder";

/// Whether this browser can show notifications at all.
pub fn is_supported() -> bool {
    web_sys::window().is_some_and(|w| js_sys::Reflect::has(&w, &JsValue::from_str("Notification")).unwrap_or(false))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Permission {
    /// Not asked yet (or the answer was dismissed).
    Ask,
    Granted,
    Denied,
}

pub fn permission() -> Permission {
    if !is_supported() {
        return Permission::Denied;
    }
    match Notification::permission() {
        NotificationPermission::Granted => Permission::Granted,
        NotificationPermission::Denied => Permission::Denied,
        _ => Permission::Ask,
    }
}

/// Asks for permission (the browser shows its own prompt) and returns the answer.
pub async fn request_permission() -> Permission {
    if !is_supported() {
        return Permission::Denied;
    }
    if let Ok(promise) = Notification::request_permission() {
        let _ = JsFuture::from(promise).await;
    }
    permission()
}

/// Shows a notification, replacing an earlier one from the app.
pub async fn show(title: &str, body: &str) -> Result<(), String> {
    if permission() != Permission::Granted {
        return Err("Notifications aren't allowed for this site.".into());
    }
    let options = NotificationOptions::new();
    options.set_body(body);
    options.set_tag(TAG);
    options.set_icon(&app_href("/icons/icon-192.png"));

    if let Some(registration) = service_worker().await
        && let Ok(promise) = registration.show_notification_with_options(title, &options)
        && JsFuture::from(promise).await.is_ok()
    {
        return Ok(());
    }
    let n = Notification::new_with_options(title, &options).map_err(|_| "The browser refused the notification.".to_owned())?;
    let focus = Closure::<dyn FnMut()>::new(|| {
        if let Some(w) = web_sys::window() {
            let _ = w.focus();
        }
    });
    n.set_onclick(Some(focus.as_ref().unchecked_ref()));
    focus.forget();
    Ok(())
}

/// The active service worker registration, if the app has one.
async fn service_worker() -> Option<ServiceWorkerRegistration> {
    let navigator = web_sys::window()?.navigator();
    if !js_sys::Reflect::has(&navigator, &JsValue::from_str("serviceWorker")).unwrap_or(false) {
        return None;
    }
    let found = JsFuture::from(navigator.service_worker().get_registration()).await.ok()?;
    found.dyn_into::<ServiceWorkerRegistration>().ok().filter(|r| r.active().is_some())
}
