use crate::models::{HistoryEntry, Movie};
use crate::text::{normalize_text, tokenize};
use std::collections::{HashMap, HashSet};

const MOOD_KEYWORDS: &[(&str, &[&str])] = &[
    ("buon", &["drama", "chinh kich", "tinh cam", "cam dong", "tam ly", "anime", "phieu luu"]),
    ("vui", &["hai", "hai huoc", "gia dinh", "phieu luu"]),
    ("hoi hop", &["giat gan", "trinh tham", "hanh dong"]),
    ("so hai", &["kinh di", "bi an", "giat gan"]),
    ("chill", &["doi thuong", "hai", "phieu luu", "gia dinh"]),
    ("quai vat", &["hanh dong", "phieu luu", "khoa hoc", "vien tuong"]),
    ("anime", &["anime", "hoat hinh"]),
    ("interstellar", &["khoa hoc", "vien tuong", "khong gian", "phieu luu"]),
];

pub fn local_smart_search(
    query: &str,
    movies: &[Movie],
    ratings: &HashMap<String, u8>,
    _history: &[HistoryEntry],
    _favorites: &[String],
) -> (Vec<String>, String) {
    let trimmed = query.trim();
    if trimmed.is_empty() {
        return (
            movies.iter().take(24).map(|m| m.id.clone()).collect(),
            "Hiển thị phim nổi bật.".to_string(),
        );
    }

    let normalized_query = normalize_text(trimmed);
    let mut tokens = tokenize(&normalized_query);
    tokens.extend(expand_mood_tokens(&tokens, &normalized_query));

    let mut scored: Vec<(&Movie, f64)> = movies
        .iter()
        .filter_map(|movie| {
            let s = score_movie(movie, &tokens, &normalized_query, ratings);
            if s > 0.0 { Some((movie, s)) } else { None }
        })
        .collect();

    scored.sort_by(|a, b| {
        b.1.total_cmp(&a.1)
            .then_with(|| normalize_text(&a.0.title).cmp(&normalize_text(&b.0.title)))
    });

    let ids: Vec<String> = scored.iter().map(|(m, _)| m.id.clone()).collect();
    let note = if ids.is_empty() {
        "Chưa thấy phim thật khớp. Hãy thử từ khóa rộng hơn.".to_string()
    } else {
        "AI offline (Rust/WASM) đã tìm theo mood, thể loại, tên phần và mô tả.".to_string()
    };
    (ids, note)
}

pub fn recommend_movies<'a>(
    movies: &'a [Movie],
    history: &[HistoryEntry],
    favorites: &[String],
    ratings: &HashMap<String, u8>,
    current_year: u32,
    limit: usize,
) -> Vec<&'a Movie> {
    let signals = build_taste_signals(movies, history, favorites);
    let mut scored: Vec<(&'a Movie, f64)> = movies
        .iter()
        .map(|m| (m, recommendation_score(m, &signals, ratings, current_year)))
        .collect();

    scored.sort_by(|a, b| {
        b.1.total_cmp(&a.1)
            .then_with(|| normalize_text(&a.0.title).cmp(&normalize_text(&b.0.title)))
    });

    scored.into_iter().take(limit).map(|(m, _)| m).collect()
}

pub fn offline_assistant_reply(
    prompt: &str,
    movies: &[Movie],
    active_movie: Option<&Movie>,
    history: &[HistoryEntry],
    favorites: &[String],
    ratings: &HashMap<String, u8>,
    current_year: u32,
) -> String {
    let trimmed = prompt.trim();
    if trimmed.is_empty() {
        return "Bạn muốn mình gợi ý theo tâm trạng, thể loại, hay một phim tương tự phim nào đó?"
            .to_string();
    }

    let normalized = normalize_text(trimmed);
    if normalized.contains("tom tat")
        || normalized.contains("noi dung")
        || normalized.contains("summary")
    {
        if let Some(active) = active_movie {
            let desc: String = if active.description.is_empty() {
                "một câu chuyện giải trí".to_string()
            } else {
                active.description.chars().take(260).collect()
            };
            return format!("Tóm tắt nhanh: {} xoay quanh {}.", active.title, desc);
        }
    }

    if normalized.contains("thu tu")
        || normalized.contains("series")
        || normalized.contains("xem truoc")
        || normalized.contains("xem sau")
    {
        if let Some(movie) = active_movie {
            if let Some(first_season) = movie.seasons.first() {
                return format!(
                    "Thứ tự xem đề xuất: xem theo thứ tự phần và tập đang hiển thị. Với phim này, bắt đầu từ {}, tập đầu tiên, rồi đi lần lượt để hệ thống auto-next và lưu lịch sử hoạt động chính xác.",
                    first_season.name
                );
            }
        }
    }

    if normalized.contains("website")
        || normalized.contains("phim moi")
        || normalized.contains("them phim")
        || normalized.contains("import")
        || normalized.contains("yeu thich")
        || normalized.contains("lich su")
    {
        return "Bạn có thể tìm nhanh ở ô trên cùng, bấm Gợi ý AI để hỏi theo tâm trạng, mở Tiện ích → Thêm phim để import link hoặc JSON, và dùng Yêu thích / Lịch sử xem để cá nhân hóa đề xuất.".to_string();
    }

    let (pick_ids, _) = local_smart_search(trimmed, movies, ratings, history, favorites);
    let mut titles: Vec<String> = pick_ids
        .iter()
        .take(5)
        .filter_map(|id| movies.iter().find(|m| &m.id == id).map(|m| m.title.clone()))
        .collect();

    if titles.is_empty() {
        titles = recommend_movies(movies, history, favorites, ratings, current_year, 5)
            .into_iter()
            .map(|m| m.title.clone())
            .collect();
    }

    format!("Gợi ý hợp gu lúc này: {}.", titles.join(", "))
}

pub fn parse_json_object(value: &str) -> serde_json::Value {
    if let Ok(parsed) = serde_json::from_str::<serde_json::Value>(value) {
        return parsed;
    }
    if let (Some(start), Some(end)) = (value.find('{'), value.rfind('}')) {
        if start < end {
            if let Ok(parsed) = serde_json::from_str::<serde_json::Value>(&value[start..=end]) {
                return parsed;
            }
        }
    }
    serde_json::json!({})
}

struct TasteSignals {
    genre_scores: HashMap<String, f64>,
    country_scores: HashMap<String, f64>,
    watched_ids: HashSet<String>,
    favorite_ids: HashSet<String>,
}

fn build_taste_signals(
    movies: &[Movie],
    history: &[HistoryEntry],
    favorites: &[String],
) -> TasteSignals {
    let mut signals = TasteSignals {
        genre_scores: HashMap::new(),
        country_scores: HashMap::new(),
        watched_ids: HashSet::new(),
        favorite_ids: HashSet::new(),
    };

    for entry in history {
        signals.watched_ids.insert(entry.movie_id.clone());
        if let Some(m) = movies.iter().find(|m| m.id == entry.movie_id) {
            add_movie_signals(&mut signals, m, 2.0);
        }
    }
    for fav_id in favorites {
        signals.favorite_ids.insert(fav_id.clone());
        if let Some(m) = movies.iter().find(|m| &m.id == fav_id) {
            add_movie_signals(&mut signals, m, 4.0);
        }
    }
    signals
}

fn add_movie_signals(signals: &mut TasteSignals, movie: &Movie, weight: f64) {
    for genre in &movie.genres {
        *signals
            .genre_scores
            .entry(normalize_text(genre))
            .or_insert(0.0) += weight;
    }
    if !movie.country.is_empty() {
        *signals
            .country_scores
            .entry(normalize_text(&movie.country))
            .or_insert(0.0) += weight;
    }
}

fn recommendation_score(
    movie: &Movie,
    signals: &TasteSignals,
    ratings: &HashMap<String, u8>,
    current_year: u32,
) -> f64 {
    let mut score = 0.0;
    for genre in &movie.genres {
        if let Some(s) = signals.genre_scores.get(&normalize_text(genre)) {
            score += s;
        }
    }
    if !movie.country.is_empty() {
        if let Some(s) = signals.country_scores.get(&normalize_text(&movie.country)) {
            score += s;
        }
    }
    if movie.is_new {
        score += 2.0;
    }
    score += (movie.views / 10.0).min(4.0);
    if movie.year.unwrap_or(0) + 2 >= current_year {
        score += 1.5;
    }
    let total_eps: usize = movie.seasons.iter().map(|s| s.episodes.len()).sum();
    score += if total_eps > 1 { 0.5 } else { 0.25 };
    if signals.favorite_ids.contains(&movie.id) {
        score -= 4.0;
    }
    if signals.watched_ids.contains(&movie.id) {
        score -= 1.0;
    }
    if let Some(&r) = ratings.get(&movie.id) {
        score += (r as f64) / 2.0;
    }
    score
}

fn score_movie(
    movie: &Movie,
    tokens: &[String],
    normalized_query: &str,
    ratings: &HashMap<String, u8>,
) -> f64 {
    let title = normalize_text(&format!("{} {}", movie.title, movie.original_title));
    let season_names = movie
        .seasons
        .iter()
        .map(|s| s.name.as_str())
        .collect::<Vec<_>>()
        .join(" ");
    let full_text = normalize_text(&format!(
        "{} {} {} {} {} {} {} {}",
        movie.title,
        movie.original_title,
        movie.description,
        movie.country,
        movie.year.map(|y| y.to_string()).unwrap_or_default(),
        movie.categories.join(" "),
        movie.genres.join(" "),
        season_names
    ));
    let full_words: Vec<&str> = full_text
        .split(|c: char| !c.is_ascii_alphanumeric())
        .filter(|w| !w.is_empty())
        .collect();
    let status_norm = normalize_text(&movie.status);

    let mut score = 0.0;
    let fallback_tokens = if tokens.is_empty() && !normalized_query.is_empty() {
        vec![normalized_query.to_string()]
    } else {
        Vec::new()
    };
    let active_tokens: &[String] = if tokens.is_empty() {
        &fallback_tokens
    } else {
        tokens
    };

    for token in active_tokens {
        if token.is_empty() {
            continue;
        }
        let tok = token.as_str();
        if title.contains(tok) {
            score += 10.0;
        }
        if full_words.iter().any(|w| *w == tok) {
            score += 4.0;
        } else if tok.len() >= 4 && full_words.iter().any(|w| w.starts_with(tok)) {
            score += 2.0;
        } else {
            score += fuzzy_title_score(tok, &title);
        }
    }

    if !normalized_query.is_empty() {
        if title.contains(normalized_query) {
            score += 24.0;
        } else if full_text.contains(normalized_query) {
            score += 14.0;
        } else if !status_norm.is_empty()
            && (status_norm == normalized_query || normalized_query.contains(&status_norm))
        {
            score += 8.0;
        }
    }

    if score > 0.0 {
        if let Some(&r) = ratings.get(&movie.id) {
            score += (r as f64) / 20.0;
        }
    }
    score
}

fn expand_mood_tokens(tokens: &[String], normalized_query: &str) -> Vec<String> {
    let mut additions = Vec::new();
    for (mood, words) in MOOD_KEYWORDS {
        if normalized_query.contains(mood) || tokens.iter().any(|t| t == mood) {
            for w in *words {
                additions.push((*w).to_string());
            }
        }
    }
    additions
}

fn fuzzy_title_score(token: &str, normalized_title: &str) -> f64 {
    if token.len() < 3 || normalized_title.is_empty() {
        return 0.0;
    }
    let compact_title: String = normalized_title
        .chars()
        .filter(|c| !c.is_whitespace())
        .collect();
    let compact_token: String = token.chars().filter(|c| !c.is_whitespace()).collect();
    if compact_title.contains(&compact_token) {
        return 4.0;
    }
    if compact_token.len() < 4 || compact_token.len() > compact_title.len() {
        return 0.0;
    }
    let mut target = compact_token.chars().peekable();
    for ch in compact_title.chars() {
        if target.peek() == Some(&ch) {
            target.next();
            if target.peek().is_none() {
                return 2.0;
            }
        }
    }
    0.0
}
