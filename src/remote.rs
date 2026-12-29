use crate::dom::{by_id, document, focus_el, is_hidden, is_visible, now_ms, scroll_into_view, window};
use std::collections::HashSet;
use wasm_bindgen::JsCast;
use web_sys::{Element, HtmlButtonElement, HtmlInputElement, HtmlSelectElement, HtmlTextAreaElement, KeyboardEvent, ScrollLogicalPosition};

#[derive(Default)]
pub struct KeyGuard {
    last_key: String,
    last_time: f64,
    down: HashSet<String>,
}

impl KeyGuard {
    pub fn should_handle(&mut self, event_type: &str, key: &str) -> bool {
        if key.is_empty() {
            return false;
        }
        if event_type == "keydown" {
            self.down.insert(key.to_string());
        } else if event_type == "keyup" {
            let now = now_ms();
            if self.down.remove(key) {
                return false;
            }
            if self.last_key == key && (now - self.last_time) < 180.0 {
                return false;
            }
        }
        self.last_key = key.to_string();
        self.last_time = now_ms();
        true
    }
}

pub fn is_tv_device() -> bool {
    let ua = window()
        .navigator()
        .user_agent()
        .unwrap_or_default()
        .to_ascii_lowercase();
    const PATTERNS: &[&str] = &[
        "smart-tv",
        "smart tv",
        "smarttv",
        "tizen",
        "webos",
        "web0s",
        "hbbtv",
        "netcast",
        "bravia",
        "android tv",
        "google tv",
        "aftb",
        "aftm",
        "afts",
        "aftt",
    ];
    PATTERNS.iter().any(|p| ua.contains(p))
}

pub fn normalize_remote_key(event: &KeyboardEvent) -> String {
    let key = event.key();
    let code = event.code();
    let key_code = event.key_code();

    if key == "Up" || code == "ArrowUp" || key_code == 38 || key_code == 19 {
        return "ArrowUp".to_string();
    }
    if key == "Down" || code == "ArrowDown" || key_code == 40 || key_code == 20 {
        return "ArrowDown".to_string();
    }
    if key == "Left" || code == "ArrowLeft" || key_code == 37 || key_code == 21 {
        return "ArrowLeft".to_string();
    }
    if key == "Right" || code == "ArrowRight" || key_code == 39 || key_code == 22 {
        return "ArrowRight".to_string();
    }
    if matches!(key.as_str(), "OK" | "Select" | "Accept")
        || code == "Enter"
        || key_code == 13
        || key_code == 23
    {
        return "Enter".to_string();
    }
    if matches!(
        key.as_str(),
        "Esc" | "Back" | "GoBack" | "BrowserBack" | "XF86Back"
    ) || matches!(key_code, 27 | 4 | 461 | 10009)
    {
        return "Escape".to_string();
    }
    if key == "MediaPlayPause" || key_code == 179 || key_code == 10252 {
        return "MediaPlayPause".to_string();
    }
    if key == " " || key == "Spacebar" || code == "Space" || key_code == 32 {
        return " ".to_string();
    }
    key
}

pub fn is_typing_target(el: Option<&Element>) -> bool {
    el.and_then(|e| e.matches("input, textarea").ok())
        .unwrap_or(false)
}

pub fn get_focus_root() -> Option<Element> {
    for id in [
        "finishedModal",
        "playerView",
        "assistantPanel",
        "adminPanel",
        "historyPanel",
        "detailView",
    ] {
        if !is_hidden(id) {
            return by_id(id);
        }
    }
    document().document_element()
}

fn is_disabled_element(el: &Element) -> bool {
    if let Ok(btn) = el.clone().dyn_into::<HtmlButtonElement>() {
        return btn.disabled();
    }
    if let Ok(inp) = el.clone().dyn_into::<HtmlInputElement>() {
        return inp.disabled();
    }
    if let Ok(sel) = el.clone().dyn_into::<HtmlSelectElement>() {
        return sel.disabled();
    }
    if let Ok(ta) = el.clone().dyn_into::<HtmlTextAreaElement>() {
        return ta.disabled();
    }
    false
}

pub fn move_focus(event: &KeyboardEvent, direction_key: &str) {
    let Some(root) = get_focus_root() else { return };
    let iframe_el = by_id("iframePlayer");
    let Ok(node_list) = root.query_selector_all(
        "[data-focusable], button, input, select, textarea, video, iframe, summary",
    ) else {
        return;
    };

    let mut candidates: Vec<Element> = Vec::new();
    for i in 0..node_list.length() {
        let Some(node) = node_list.item(i) else { continue };
        let Ok(el) = node.dyn_into::<Element>() else { continue };
        if iframe_el.as_ref().map(|f| f == &el).unwrap_or(false) {
            continue;
        }
        if is_visible(&el) && !is_disabled_element(&el) {
            candidates.push(el);
        }
    }
    if candidates.is_empty() {
        return;
    }

    let active = document().active_element();
    let Some(active_el) = active.filter(|a| candidates.iter().any(|c| c == a)) else {
        focus_el(candidates.first());
        return;
    };

    let (dx, dy) = match direction_key {
        "ArrowUp" => (0.0, -1.0),
        "ArrowDown" => (0.0, 1.0),
        "ArrowLeft" => (-1.0, 0.0),
        "ArrowRight" => (1.0, 0.0),
        _ => return,
    };

    let cur = active_el.get_bounding_client_rect();
    let cur_x = cur.left() + cur.width() / 2.0;
    let cur_y = cur.top() + cur.height() / 2.0;

    let mut best: Option<(Element, f64)> = None;
    for el in candidates {
        if el == active_el {
            continue;
        }
        let rect = el.get_bounding_client_rect();
        let delta_x = (rect.left() + rect.width() / 2.0) - cur_x;
        let delta_y = (rect.top() + rect.height() / 2.0) - cur_y;
        let primary = if dx != 0.0 { delta_x * dx } else { delta_y * dy };
        let secondary = if dx != 0.0 {
            delta_y.abs()
        } else {
            delta_x.abs()
        };
        if primary <= 8.0 {
            continue;
        }
        let score = primary * 2.0 + secondary;
        if best.as_ref().map(|(_, s)| score < *s).unwrap_or(true) {
            best = Some((el, score));
        }
    }

    if let Some((next_el, _)) = best {
        event.prevent_default();
        focus_el(Some(&next_el));
        scroll_into_view(&next_el, ScrollLogicalPosition::Nearest, false);
    }
}
