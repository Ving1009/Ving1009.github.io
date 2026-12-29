use crate::ai::{local_smart_search, offline_assistant_reply, parse_json_object};
use crate::models::{HistoryEntry, Movie};
use crate::storage::{get_string, set_string, KEY_GROQ_API};
use js_sys::{Function, JSON, Reflect};
use serde_json::{json, Value};
use std::collections::HashMap;
use wasm_bindgen::closure::Closure;
use wasm_bindgen::prelude::*;
use wasm_bindgen_futures::JsFuture;
use web_sys::{AbortController, Headers, Request, RequestInit, RequestMode, Response};

const API_URL: &str = "https://api.groq.com/openai/v1/chat/completions";
const DEFAULT_MODEL: &str = "llama-3.3-70b-versatile";
const TIMEOUT_MS: i32 = 20_000;

pub fn get_api_key() -> String {
    if let Some(win) = web_sys::window() {
        if let Ok(val) = Reflect::get(&win, &JsValue::from_str("GROQ_API_KEY")) {
            if let Some(s) = val.as_string() {
                let trimmed = s.trim();
                if !trimmed.is_empty() {
                    return trimmed.to_string();
                }
            }
        }
    }
    get_string(KEY_GROQ_API).trim().to_string()
}

pub fn set_api_key(value: &str) -> String {
    let trimmed = value.trim().to_string();
    set_string(KEY_GROQ_API, &trimmed);
    if let Some(win) = web_sys::window() {
        let _ = Reflect::set(
            &win,
            &JsValue::from_str("GROQ_API_KEY"),
            &JsValue::from_str(&trimmed),
        );
    }
    trimmed
}

pub fn is_configured() -> bool {
    let key = get_api_key();
    !key.is_empty() && !key.starts_with('[')
}

pub async fn chat(
    messages: Value,
    temperature: f64,
    max_tokens: u32,
    json_object: bool,
) -> Result<String, String> {
    let key = get_api_key();
    if !is_configured() {
        return Err("Chưa cấu hình Groq API key.".to_string());
    }

    let win = web_sys::window().ok_or_else(|| "Không có window.".to_string())?;
    let mut payload = json!({
        "model": DEFAULT_MODEL,
        "messages": messages,
        "temperature": temperature,
        "max_tokens": max_tokens,
    });
    if json_object {
        payload["response_format"] = json!({ "type": "json_object" });
    }
    let body_str = payload.to_string();

    let opts = RequestInit::new();
    opts.set_method("POST");
    opts.set_mode(RequestMode::Cors);
    opts.set_body(&JsValue::from_str(&body_str));

    let headers = Headers::new().map_err(|_| "Không tạo được headers.".to_string())?;
    let _ = headers.set("Content-Type", "application/json");
    let _ = headers.set("Authorization", &format!("Bearer {key}"));
    opts.set_headers(&headers);

    let controller = AbortController::new().ok();
    let mut timeout_id: Option<i32> = None;
    let mut _abort_cb: Option<Closure<dyn FnMut()>> = None;

    if let Some(ref ctrl) = controller {
        opts.set_signal(Some(&ctrl.signal()));
        let ctrl_clone = ctrl.clone();
        let cb = Closure::once(move || {
            ctrl_clone.abort();
        });
        if let Ok(id) = win.set_timeout_with_callback_and_timeout_and_arguments_0(
            cb.as_ref().unchecked_ref::<Function>(),
            TIMEOUT_MS,
        ) {
            timeout_id = Some(id);
            _abort_cb = Some(cb);
        }
    }

    let request = Request::new_with_str_and_init(API_URL, &opts)
        .map_err(|_| "Không khởi tạo được Groq request.".to_string())?;
    let resp_res = JsFuture::from(win.fetch_with_request(&request)).await;

    if let Some(id) = timeout_id {
        win.clear_timeout_with_handle(id);
    }

    let resp_val = match resp_res {
        Ok(val) => val,
        Err(err) => {
            let name = Reflect::get(&err, &JsValue::from_str("name"))
                .ok()
                .and_then(|v| v.as_string())
                .unwrap_or_default();
            if name == "AbortError" {
                return Err("Groq API quá thời gian chờ.".to_string());
            }
            return Err("Không kết nối được Groq API.".to_string());
        }
    };

    let resp: Response = resp_val
        .dyn_into()
        .map_err(|_| "Phản hồi Groq không hợp lệ.".to_string())?;

    if !resp.ok() {
        let status = resp.status();
        let text = match resp.text() {
            Ok(p) => JsFuture::from(p)
                .await
                .ok()
                .and_then(|v| v.as_string())
                .unwrap_or_default(),
            Err(_) => String::new(),
        };
        let preview: String = text.chars().take(180).collect();
        return Err(format!("Groq API lỗi {status}: {preview}"));
    }

    let json_promise = resp
        .json()
        .map_err(|_| "Không đọc được JSON từ Groq.".to_string())?;
    let json_val = JsFuture::from(json_promise)
        .await
        .map_err(|_| "Không phân tích được JSON từ Groq.".to_string())?;
    let json_str = JSON::stringify(&json_val)
        .ok()
        .and_then(|s| s.as_string())
        .unwrap_or_default();
    let parsed: Value = serde_json::from_str(&json_str).unwrap_or(Value::Null);

    let content = parsed
        .pointer("/choices/0/message/content")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .trim()
        .to_string();

    Ok(content)
}

pub async fn smart_search(
    query: String,
    movies: Vec<Movie>,
    active_movie: Option<Movie>,
    favorites: Vec<String>,
    history: Vec<HistoryEntry>,
    ratings: HashMap<String, u8>,
) -> (Vec<String>, String) {
    let trimmed = query.trim();
    if trimmed.is_empty() {
        return (
            movies.iter().take(24).map(|m| m.id.clone()).collect(),
            "Hiển thị phim nổi bật.".to_string(),
        );
    }

    if is_configured() {
        let catalog: Vec<Value> = movies
            .iter()
            .map(|m| {
                let desc: String = m.description.chars().take(140).collect();
                json!({
                    "id": m.id,
                    "title": m.title,
                    "originalTitle": m.original_title,
                    "year": m.year,
                    "country": m.country,
                    "genres": m.genres,
                    "categories": m.categories,
                    "description": desc,
                })
            })
            .collect();

        let messages = json!([
            {
                "role": "system",
                "content": "Bạn là AI tìm phim cho website V Hub. Chỉ trả JSON hợp lệ dạng {\"ids\":[\"movie-id\"],\"note\":\"lý do ngắn\"}. Ưu tiên kết quả gần đúng, hiểu tiếng Việt không dấu, mood, thể loại, phim tương tự. Không bịa id ngoài catalog."
            },
            {
                "role": "user",
                "content": json!({
                    "query": trimmed,
                    "watchContext": compact_context(&movies, active_movie.as_ref(), &favorites, &history),
                    "catalog": catalog
                }).to_string()
            }
        ]);

        if let Ok(content) = chat(messages, 0.2, 700, true).await {
            let parsed = parse_json_object(&content);
            let ids: Vec<String> = parsed
                .get("ids")
                .and_then(|v| v.as_array())
                .map(|arr| {
                    arr.iter()
                        .filter_map(|v| v.as_str())
                        .filter(|id| movies.iter().any(|m| m.id == *id))
                        .map(|s| s.to_string())
                        .collect()
                })
                .unwrap_or_default();

            if !ids.is_empty() {
                let note = parsed
                    .get("note")
                    .and_then(|v| v.as_str())
                    .filter(|s| !s.trim().is_empty())
                    .unwrap_or("AI đã chọn các phim gần nhất với yêu cầu.")
                    .to_string();
                return (ids, note);
            }
        }
    }

    local_smart_search(trimmed, &movies, &ratings, &history, &favorites)
}

pub async fn assistant_reply(
    prompt: String,
    movies: Vec<Movie>,
    active_movie: Option<Movie>,
    favorites: Vec<String>,
    history: Vec<HistoryEntry>,
    ratings: HashMap<String, u8>,
    current_year: u32,
) -> String {
    let trimmed = prompt.trim();
    if trimmed.is_empty() {
        return "Bạn muốn mình gợi ý theo tâm trạng, thể loại, hay một phim tương tự phim nào đó?"
            .to_string();
    }

    if is_configured() {
        let catalog: Vec<Value> = movies
            .iter()
            .map(|m| {
                let desc: String = m.description.chars().take(120).collect();
                let eps: usize = m.seasons.iter().map(|s| s.episodes.len()).sum();
                json!({
                    "id": m.id,
                    "title": m.title,
                    "originalTitle": m.original_title,
                    "year": m.year,
                    "genres": m.genres,
                    "description": desc,
                    "episodes": eps
                })
            })
            .collect();

        let messages = json!([
            {
                "role": "system",
                "content": "Bạn là AI Assistant cho website xem phim V Hub. Trả lời tiếng Việt, ngắn gọn, hữu ích. Có thể gợi ý phim, tóm tắt nội dung, giải thích thứ tự xem series, hướng dẫn dùng website. Chỉ đề xuất phim có trong catalog nếu người dùng hỏi phim để xem ngay."
            },
            {
                "role": "user",
                "content": json!({
                    "prompt": trimmed,
                    "context": compact_context(&movies, active_movie.as_ref(), &favorites, &history),
                    "catalog": catalog
                }).to_string()
            }
        ]);

        if let Ok(reply) = chat(messages, 0.55, 850, false).await {
            if !reply.is_empty() {
                return reply;
            }
        }
    }

    offline_assistant_reply(
        trimmed,
        &movies,
        active_movie.as_ref(),
        &history,
        &favorites,
        &ratings,
        current_year,
    )
}

fn compact_context(
    movies: &[Movie],
    active_movie: Option<&Movie>,
    favorites: &[String],
    history: &[HistoryEntry],
) -> Value {
    let fav_titles: Vec<String> = favorites
        .iter()
        .take(8)
        .filter_map(|id| movies.iter().find(|m| &m.id == id).map(|m| m.title.clone()))
        .collect();
    let hist: Vec<Value> = history
        .iter()
        .take(10)
        .map(|entry| {
            let title = movies
                .iter()
                .find(|m| m.id == entry.movie_id)
                .map(|m| m.title.clone())
                .unwrap_or_else(|| entry.movie_id.clone());
            json!({
                "title": title,
                "episode": entry.episode_title,
                "updatedAt": if entry.updated_at > 0.0 { entry.updated_at } else { entry.watched_at }
            })
        })
        .collect();
    let active = active_movie.map(|m| {
        let desc: String = m.description.chars().take(260).collect();
        json!({
            "title": m.title,
            "genres": m.genres,
            "description": desc
        })
    });

    json!({
        "favorites": fav_titles,
        "history": hist,
        "activeMovie": active
    })
}
