use serde::{de::DeserializeOwned, Serialize};
use web_sys::Storage;

pub const KEY_PROGRESS: &str = "vhub_progress_v2";
pub const KEY_FAVORITES: &str = "vhub_favorites_v2";
pub const KEY_HISTORY: &str = "vhub_history_v2";
pub const KEY_SETTINGS: &str = "vhub_settings_v2";
pub const KEY_IMPORTED: &str = "vhub_imported_movies_v2";
pub const KEY_RATINGS: &str = "vhub_ratings_v2";
pub const KEY_COMMENTS: &str = "vhub_comments_v2";
pub const KEY_GROQ_API: &str = "vhub_groq_api_key";

pub const LEGACY_PROGRESS: &str = "tv_movie_hub_progress";
pub const LEGACY_FAVORITES: &str = "tv_movie_hub_favorites";
pub const LEGACY_SETTINGS: &str = "tv_movie_hub_settings";

fn local_storage() -> Option<Storage> {
    web_sys::window()?.local_storage().ok().flatten()
}

pub fn load_json<T: DeserializeOwned>(key: &str) -> Option<T> {
    let storage = local_storage()?;
    let raw = storage.get_item(key).ok().flatten()?;
    if raw.trim().is_empty() {
        return None;
    }
    serde_json::from_str(&raw).ok()
}

pub fn load_json_with_legacy<T: DeserializeOwned + Default>(key: &str, legacy_key: &str) -> T {
    load_json(key)
        .or_else(|| load_json(legacy_key))
        .unwrap_or_default()
}

pub fn save_json<T: Serialize>(key: &str, value: &T) -> bool {
    let Some(storage) = local_storage() else {
        return false;
    };
    let Ok(serialized) = serde_json::to_string(value) else {
        return false;
    };
    storage.set_item(key, &serialized).is_ok()
}

pub fn get_string(key: &str) -> String {
    local_storage()
        .and_then(|s| s.get_item(key).ok().flatten())
        .unwrap_or_default()
}

pub fn set_string(key: &str, value: &str) {
    if let Some(storage) = local_storage() {
        let trimmed = value.trim();
        if trimmed.is_empty() {
            let _ = storage.remove_item(key);
        } else {
            let _ = storage.set_item(key, trimmed);
        }
    }
}
