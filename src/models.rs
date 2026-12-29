use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Episode {
    pub id: String,
    pub title: String,
    pub video_url: String,
    #[serde(default)]
    pub duration_seconds: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Season {
    pub name: String,
    #[serde(default)]
    pub episodes: Vec<Episode>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Movie {
    pub id: String,
    pub title: String,
    #[serde(default)]
    pub original_title: String,
    pub thumbnail: String,
    #[serde(default)]
    pub banner: String,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub category: Vec<String>,
    #[serde(default)]
    pub categories: Vec<String>,
    #[serde(default)]
    pub genres: Vec<String>,
    #[serde(default)]
    pub country: String,
    #[serde(default)]
    pub year: Option<u32>,
    #[serde(default)]
    pub status: String,
    #[serde(default = "default_true")]
    pub is_new: bool,
    #[serde(default)]
    pub views: f64,
    #[serde(default)]
    pub rating: f64,
    #[serde(default)]
    pub runtime_minutes: u64,
    #[serde(default)]
    pub updated_at: f64,
    #[serde(default)]
    pub source: String,
    #[serde(default)]
    pub seasons: Vec<Season>,
}

fn default_true() -> bool {
    true
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct EpisodePosition {
    #[serde(default)]
    pub current_time: u64,
    #[serde(default)]
    pub duration: u64,
    #[serde(default)]
    pub updated_at: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct MovieProgress {
    #[serde(default)]
    pub season_index: usize,
    #[serde(default)]
    pub episode_index: usize,
    #[serde(default)]
    pub current_time: u64,
    #[serde(default)]
    pub duration: u64,
    #[serde(default)]
    pub updated_at: f64,
    #[serde(default)]
    pub watched: HashMap<String, bool>,
    #[serde(default)]
    pub episode_positions: HashMap<String, EpisodePosition>,
    #[serde(default)]
    pub source_type: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct HistoryEntry {
    #[serde(default)]
    pub key: String,
    #[serde(default)]
    pub movie_id: String,
    #[serde(default)]
    pub season_index: usize,
    #[serde(default)]
    pub episode_index: usize,
    #[serde(default)]
    pub episode_title: String,
    #[serde(default)]
    pub current_time: f64,
    #[serde(default)]
    pub watched: bool,
    #[serde(default)]
    pub updated_at: f64,
    #[serde(default)]
    pub watched_at: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Settings {
    #[serde(default = "default_true")]
    pub autoplay: bool,
    #[serde(default = "default_theme")]
    pub theme: String,
    #[serde(default)]
    pub remote_navigation: bool,
}

fn default_theme() -> String {
    "cinema".to_string()
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            autoplay: true,
            theme: default_theme(),
            remote_navigation: false,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Comment {
    pub id: String,
    pub body: String,
    pub created_at: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct SeasonPresentation {
    pub title: String,
    pub base_title: String,
    pub language: String,
    pub year: String,
    pub kind: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct RelativeEpisode {
    pub season_index: usize,
    pub episode_index: usize,
}

#[derive(Debug, Clone)]
pub struct FilterState {
    pub query: String,
    pub genre: String,
    pub year: String,
    pub country: String,
    pub status: String,
    pub episode_mode: String,
    pub sort: String,
}

impl FilterState {
    pub fn active_filter_count(&self) -> usize {
        let mut count = 0;
        if self.genre != "all" { count += 1; }
        if self.year != "all" { count += 1; }
        if self.country != "all" { count += 1; }
        if self.status != "all" { count += 1; }
        if self.episode_mode != "all" { count += 1; }
        if self.sort != "smart" { count += 1; }
        count
    }
}

impl Default for FilterState {
    fn default() -> Self {
        Self {
            query: String::new(),
            genre: "all".to_string(),
            year: "all".to_string(),
            country: "all".to_string(),
            status: "all".to_string(),
            episode_mode: "all".to_string(),
            sort: "smart".to_string(),
        }
    }
}

#[derive(Debug, Clone)]
pub struct NavItem {
    pub id: &'static str,
    pub label: &'static str,
    pub eyebrow: &'static str,
}

pub const NAV_ITEMS: &[NavItem] = &[
    NavItem { id: "all", label: "Tất cả", eyebrow: "Thư viện" },
    NavItem { id: "new", label: "Mới nhất", eyebrow: "Mới cập nhật" },
    NavItem { id: "trending", label: "Nổi bật", eyebrow: "Xem nhiều" },
    NavItem { id: "movie", label: "Phim lẻ", eyebrow: "Điện ảnh" },
    NavItem { id: "series", label: "Phim bộ", eyebrow: "Nhiều tập" },
    NavItem { id: "animation", label: "Hoạt hình", eyebrow: "Anime & Hoạt hình" },
    NavItem { id: "favorites", label: "Yêu thích", eyebrow: "Đã lưu" },
    NavItem { id: "continue", label: "Đang xem", eyebrow: "Tiếp tục" },
];

pub const EPISODE_PAGE_SIZE: usize = 48;

pub fn category_id_to_name(id: &str) -> Option<&'static str> {
    match id {
        "movie" => Some("Phim lẻ"),
        "series" => Some("Phim bộ"),
        "animation" => Some("Hoạt hình"),
        _ => None,
    }
}
