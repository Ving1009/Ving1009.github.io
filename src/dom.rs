use js_sys::{Array, Date, Function, Object, Promise, Reflect};
use wasm_bindgen::prelude::*;
use wasm_bindgen::JsCast;
use web_sys::{
    Document, Element, FocusOptions, HtmlButtonElement, HtmlDetailsElement, HtmlElement,
    HtmlFormElement, HtmlIFrameElement, HtmlImageElement, HtmlInputElement, HtmlSelectElement,
    HtmlTextAreaElement, HtmlVideoElement, ScrollBehavior, ScrollIntoViewOptions,
    ScrollLogicalPosition, ScrollToOptions, Window,
};

pub fn window() -> Window {
    web_sys::window().expect("no global window")
}

pub fn document() -> Document {
    window().document().expect("no document")
}

pub fn by_id(id: &str) -> Option<Element> {
    document().get_element_by_id(id)
}

pub fn html_el(id: &str) -> Option<HtmlElement> {
    by_id(id)?.dyn_into::<HtmlElement>().ok()
}

pub fn input_el(id: &str) -> Option<HtmlInputElement> {
    by_id(id)?.dyn_into::<HtmlInputElement>().ok()
}

pub fn select_el(id: &str) -> Option<HtmlSelectElement> {
    by_id(id)?.dyn_into::<HtmlSelectElement>().ok()
}

pub fn button_el(id: &str) -> Option<HtmlButtonElement> {
    by_id(id)?.dyn_into::<HtmlButtonElement>().ok()
}

pub fn textarea_el(id: &str) -> Option<HtmlTextAreaElement> {
    by_id(id)?.dyn_into::<HtmlTextAreaElement>().ok()
}

pub fn video_el(id: &str) -> Option<HtmlVideoElement> {
    by_id(id)?.dyn_into::<HtmlVideoElement>().ok()
}

pub fn iframe_el(id: &str) -> Option<HtmlIFrameElement> {
    by_id(id)?.dyn_into::<HtmlIFrameElement>().ok()
}

pub fn img_el(id: &str) -> Option<HtmlImageElement> {
    by_id(id)?.dyn_into::<HtmlImageElement>().ok()
}

pub fn details_el(id: &str) -> Option<HtmlDetailsElement> {
    by_id(id)?.dyn_into::<HtmlDetailsElement>().ok()
}

pub fn form_el(id: &str) -> Option<HtmlFormElement> {
    by_id(id)?.dyn_into::<HtmlFormElement>().ok()
}

pub fn set_hidden(id: &str, hidden: bool) {
    if let Some(el) = html_el(id) {
        el.set_hidden(hidden);
    }
}

pub fn is_hidden(id: &str) -> bool {
    html_el(id).map(|el| el.hidden()).unwrap_or(true)
}

pub fn set_text(id: &str, text: &str) {
    if let Some(el) = by_id(id) {
        el.set_text_content(Some(text));
    }
}

pub fn set_html(id: &str, html: &str) {
    if let Some(el) = by_id(id) {
        el.set_inner_html(html);
    }
}

pub fn set_disabled(id: &str, disabled: bool) {
    if let Some(btn) = button_el(id) {
        btn.set_disabled(disabled);
    }
}

pub fn set_attr(id: &str, name: &str, value: &str) {
    if let Some(el) = by_id(id) {
        let _ = el.set_attribute(name, value);
    }
}

pub fn focus_el(el: Option<&Element>) {
    let Some(el) = el else { return };
    if let Ok(html) = el.clone().dyn_into::<HtmlElement>() {
        let opts = FocusOptions::new();
        opts.set_prevent_scroll(true);
        if html.focus_with_options(&opts).is_err() {
            let _ = html.focus();
        }
    }
}

pub fn focus_id(id: &str) {
    if let Some(el) = by_id(id) {
        focus_el(Some(&el));
    }
}

pub fn is_visible(el: &Element) -> bool {
    if let Ok(html) = el.clone().dyn_into::<HtmlElement>() {
        if html.hidden() {
            return false;
        }
    }
    let rect = el.get_bounding_client_rect();
    if rect.width() <= 0.0 || rect.height() <= 0.0 {
        return false;
    }
    if let Ok(Some(style)) = window().get_computed_style(el) {
        let vis = style.get_property_value("visibility").unwrap_or_default();
        let disp = style.get_property_value("display").unwrap_or_default();
        return vis != "hidden" && disp != "none";
    }
    true
}

pub fn scroll_into_view(el: &Element, block: ScrollLogicalPosition, smooth: bool) {
    let opts = ScrollIntoViewOptions::new();
    opts.set_block(block);
    opts.set_inline(ScrollLogicalPosition::Nearest);
    opts.set_behavior(if smooth {
        ScrollBehavior::Smooth
    } else {
        ScrollBehavior::Auto
    });
    el.scroll_into_view_with_scroll_into_view_options(&opts);
}

pub fn scroll_window_top() {
    let opts = ScrollToOptions::new();
    opts.set_top(0.0);
    opts.set_behavior(ScrollBehavior::Auto);
    window().scroll_to_with_scroll_to_options(&opts);
}

pub fn now_ms() -> f64 {
    Date::now()
}

pub fn current_year() -> u32 {
    Date::new_0().get_full_year()
}

pub fn format_date_vi(timestamp_ms: f64) -> String {
    if timestamp_ms <= 0.0 || !timestamp_ms.is_finite() {
        return "vừa xong".to_string();
    }
    let d = Date::new(&JsValue::from_f64(timestamp_ms));
    let day = d.get_date();
    let month = d.get_month() + 1;
    let year = d.get_full_year();
    let hours = d.get_hours();
    let mins = d.get_minutes();
    format!("{day:02}/{month:02}/{year} {hours:02}:{mins:02}")
}

pub fn escape_selector_attr(value: &str) -> String {
    let mut out = String::with_capacity(value.len());
    for ch in value.chars() {
        if ch == '"' || ch == '\\' {
            out.push('\\');
        }
        out.push(ch);
    }
    out
}

pub fn unregister_legacy_service_workers() {
    let win = window();
    let proto = win.location().protocol().unwrap_or_default();
    if proto != "http:" && proto != "https:" {
        return;
    }
    let nav = win.navigator();
    if !Reflect::has(&nav, &JsValue::from_str("serviceWorker")).unwrap_or(false) {
        return;
    }
    let sw = nav.service_worker();
    let promise = sw.get_registrations();
    wasm_bindgen_futures::spawn_local(async move {
        if let Ok(val) = wasm_bindgen_futures::JsFuture::from(promise).await {
            let arr = Array::from(&val);
            for item in arr.iter() {
                if let Ok(reg) = item.dyn_into::<web_sys::ServiceWorkerRegistration>() {
                    if let Ok(p) = reg.unregister() {
                        let _ = wasm_bindgen_futures::JsFuture::from(p).await;
                    }
                }
            }
        }
    });
}

pub fn request_fullscreen(el: &Element) -> Option<Promise> {
    for method in [
        "requestFullscreen",
        "webkitRequestFullscreen",
        "msRequestFullscreen",
    ] {
        if let Ok(func_val) = Reflect::get(el, &JsValue::from_str(method)) {
            if let Ok(func) = func_val.dyn_into::<Function>() {
                if let Ok(res) = func.call0(el) {
                    if let Ok(p) = res.dyn_into::<Promise>() {
                        return Some(p);
                    }
                    return None;
                }
            }
        }
    }
    None
}

pub fn exit_fullscreen() {
    let doc = document();
    let has_fs = doc.fullscreen_element().is_some()
        || Reflect::get(&doc, &JsValue::from_str("webkitFullscreenElement"))
            .ok()
            .map(|v| !v.is_null() && !v.is_undefined())
            .unwrap_or(false);
    if !has_fs {
        return;
    }
    for method in ["exitFullscreen", "webkitExitFullscreen", "msExitFullscreen"] {
        if let Ok(func_val) = Reflect::get(&doc, &JsValue::from_str(method)) {
            if let Ok(func) = func_val.dyn_into::<Function>() {
                if let Ok(res) = func.call0(&doc) {
                    if let Ok(p) = res.dyn_into::<Promise>() {
                        wasm_bindgen_futures::spawn_local(async move {
                            let _ = wasm_bindgen_futures::JsFuture::from(p).await;
                        });
                    }
                    return;
                }
            }
        }
    }
}

pub fn lock_landscape_orientation() -> Result<Option<Promise>, &'static str> {
    let screen = window()
        .screen()
        .map_err(|_| "Thiết bị này chưa hỗ trợ tự xoay ngang.")?;
    let orientation = Reflect::get(&screen, &JsValue::from_str("orientation"))
        .ok()
        .filter(|v| !v.is_null() && !v.is_undefined())
        .ok_or("Thiết bị này chưa hỗ trợ tự xoay ngang.")?;
    let lock_fn = Reflect::get(&orientation, &JsValue::from_str("lock"))
        .ok()
        .and_then(|v| v.dyn_into::<Function>().ok())
        .ok_or("Thiết bị này chưa hỗ trợ tự xoay ngang.")?;
    let res = lock_fn
        .call1(&orientation, &JsValue::from_str("landscape"))
        .map_err(|_| "Hãy cho phép toàn màn hình để xoay ngang.")?;
    Ok(res.dyn_into::<Promise>().ok())
}

pub fn unlock_screen_orientation() {
    if let Ok(screen) = window().screen() {
        if let Ok(orientation) = Reflect::get(&screen, &JsValue::from_str("orientation")) {
            if let Ok(unlock) = Reflect::get(&orientation, &JsValue::from_str("unlock")) {
                if let Ok(func) = unlock.dyn_into::<Function>() {
                    let _ = func.call0(&orientation);
                }
            }
        }
    }
}

pub fn write_clipboard(text: &str) -> Option<Promise> {
    let nav = window().navigator();
    let clip = Reflect::get(&nav, &JsValue::from_str("clipboard")).ok()?;
    if clip.is_null() || clip.is_undefined() {
        return None;
    }
    let write_fn = Reflect::get(&clip, &JsValue::from_str("writeText"))
        .ok()?
        .dyn_into::<Function>()
        .ok()?;
    write_fn
        .call1(&clip, &JsValue::from_str(text))
        .ok()?
        .dyn_into::<Promise>()
        .ok()
}

pub fn try_native_share(title: &str, text: &str, url: &str) -> Option<Promise> {
    let nav = window().navigator();
    let share_fn = Reflect::get(&nav, &JsValue::from_str("share"))
        .ok()?
        .dyn_into::<Function>()
        .ok()?;
    let data = Object::new();
    let _ = Reflect::set(&data, &JsValue::from_str("title"), &JsValue::from_str(title));
    let _ = Reflect::set(&data, &JsValue::from_str("text"), &JsValue::from_str(text));
    let _ = Reflect::set(&data, &JsValue::from_str("url"), &JsValue::from_str(url));
    share_fn
        .call1(&nav, &data)
        .ok()?
        .dyn_into::<Promise>()
        .ok()
}

pub fn load_movie_data_json() -> serde_json::Value {
    let win = window();
    let Ok(val) = Reflect::get(&win, &JsValue::from_str("MOVIE_DATA")) else {
        return serde_json::Value::Array(Vec::new());
    };
    if val.is_null() || val.is_undefined() {
        return serde_json::Value::Array(Vec::new());
    }
    let Ok(json_str) = js_sys::JSON::stringify(&val) else {
        return serde_json::Value::Array(Vec::new());
    };
    let Some(s) = json_str.as_string() else {
        return serde_json::Value::Array(Vec::new());
    };
    serde_json::from_str(&s).unwrap_or_else(|_| serde_json::Value::Array(Vec::new()))
}

pub fn hls_is_supported() -> bool {
    let win = window();
    let Ok(hls) = Reflect::get(&win, &JsValue::from_str("Hls")) else {
        return false;
    };
    if hls.is_null() || hls.is_undefined() {
        return false;
    }
    let Ok(is_sup) = Reflect::get(&hls, &JsValue::from_str("isSupported")) else {
        return false;
    };
    let Ok(func) = is_sup.dyn_into::<Function>() else {
        return false;
    };
    func.call0(&hls)
        .ok()
        .and_then(|v| v.as_bool())
        .unwrap_or(false)
}

pub fn create_hls_instance(max_buffer_length: u32) -> Option<JsValue> {
    let win = window();
    let hls_ctor = Reflect::get(&win, &JsValue::from_str("Hls"))
        .ok()?
        .dyn_into::<Function>()
        .ok()?;
    let cfg = Object::new();
    let _ = Reflect::set(
        &cfg,
        &JsValue::from_str("maxBufferLength"),
        &JsValue::from_f64(max_buffer_length as f64),
    );
    let args = Array::of1(&cfg);
    Reflect::construct(&hls_ctor, &args).ok()
}

pub fn hls_call_1(hls: &JsValue, method: &str, arg: &JsValue) {
    if let Ok(func_val) = Reflect::get(hls, &JsValue::from_str(method)) {
        if let Ok(func) = func_val.dyn_into::<Function>() {
            let _ = func.call1(hls, arg);
        }
    }
}

pub fn hls_call_0(hls: &JsValue, method: &str) {
    if let Ok(func_val) = Reflect::get(hls, &JsValue::from_str(method)) {
        if let Ok(func) = func_val.dyn_into::<Function>() {
            let _ = func.call0(hls);
        }
    }
}
