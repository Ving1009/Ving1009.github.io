use crate::catalog::{
    format_episode_summary, get_category_movies, get_display_rating, get_episode_progress,
    get_episode_status, get_logical_episode_count, get_movie_category_text, get_progress_text,
    get_progress_width, get_watched_episode_count,
};
use crate::dom::format_date_vi;
use crate::models::{
    Comment, HistoryEntry, Movie, MovieProgress, EPISODE_PAGE_SIZE, NAV_ITEMS,
};
use crate::text::{escape_attr, escape_html, get_season_presentation, readable_episode_title};
use serde_json::json;
use std::collections::HashMap;

pub fn render_navigation_html(
    movies: &[Movie],
    active_category: &str,
    progress: &HashMap<String, MovieProgress>,
    favorites: &[String],
    ratings: &HashMap<String, u8>,
) -> String {
    let mut out = String::from("<p class=\"nav-caption\">Khám phá</p><div class=\"nav-button-list\">");
    for item in NAV_ITEMS {
        let count = get_category_movies(movies, item.id, progress, favorites, ratings).len();
        let active = active_category == item.id;
        out.push_str(&format!(
            "<button class=\"nav-button{cls}\" type=\"button\" data-category-id=\"{id}\" data-focusable aria-pressed=\"{active}\">\
            <span>{label}</span><span class=\"nav-count\">{count}</span></button>",
            cls = if active { " active" } else { "" },
            id = escape_attr(item.id),
            label = escape_html(item.label),
        ));
    }
    out.push_str("</div>");
    out
}

pub fn render_hero_html(movie: &Movie, progress: Option<&MovieProgress>) -> String {
    let meta = build_meta_badges(movie)
        .into_iter()
        .take(5)
        .collect::<String>();
    let desc = if movie.description.is_empty() {
        "Một lựa chọn nổi bật trong thư viện."
    } else {
        &movie.description
    };
    let play_label = if progress.is_some() {
        "▶ Xem tiếp"
    } else {
        "▶ Phát ngay"
    };
    format!(
        "<div class=\"hero-copy\">\
        <p class=\"eyebrow\">PHIM NỔI BẬT · V HUB CINEMA</p>\
        <h2>{title}</h2>\
        <p>{desc}</p>\
        <div class=\"badge-line\">{meta}</div>\
        <div class=\"hero-actions\">\
        <button class=\"primary-button\" type=\"button\" data-hero-play=\"{id}\" data-focusable>{play_label}</button>\
        <button class=\"secondary-button\" type=\"button\" data-hero-detail=\"{id}\" data-focusable>ⓘ Thông tin phim</button>\
        </div></div>",
        title = escape_html(&movie.title),
        desc = escape_html(desc),
        id = escape_attr(&movie.id),
    )
}

pub fn build_meta_badges(movie: &Movie) -> Vec<String> {
    let mut badges = Vec::new();
    if let Some(year) = movie.year {
        badges.push(format!("<span class=\"badge\">{year}</span>"));
    }
    if !movie.country.is_empty() {
        badges.push(format!(
            "<span class=\"badge\">{}</span>",
            escape_html(&movie.country)
        ));
    }
    badges.push(format!(
        "<span class=\"badge\">{}</span>",
        escape_html(&format_episode_summary(movie))
    ));
    for genre in movie.genres.iter().take(3) {
        badges.push(format!(
            "<span class=\"badge\">{}</span>",
            escape_html(genre)
        ));
    }
    badges
}

pub fn render_movie_card_html(
    movie: &Movie,
    variant: &str,
    progress: &HashMap<String, MovieProgress>,
    favorites: &[String],
    ratings: &HashMap<String, u8>,
) -> String {
    let prog = progress.get(&movie.id);
    let ep_count = get_logical_episode_count(movie);
    let watched_count = get_watched_episode_count(movie, prog);
    let rating = get_display_rating(movie, ratings);
    let classes = if variant == "row" {
        "movie-card row-card"
    } else {
        "movie-card"
    };
    let mut badges = build_meta_badges(movie);

    if watched_count > 0 {
        badges.push(format!(
            "<span class=\"badge watched\">{watched_count}/{ep_count} đã xem</span>"
        ));
    }
    if let Some(p) = prog {
        let ep_label = movie
            .seasons
            .get(p.season_index)
            .and_then(|s| s.episodes.get(p.episode_index))
            .map(|e| e.title.as_str())
            .unwrap_or("Đang xem");
        badges.push(format!(
            "<span class=\"badge progress\">{}</span>",
            escape_html(ep_label)
        ));
    }
    if favorites.iter().any(|id| id == &movie.id) {
        badges.push("<span class=\"badge favorite\">Yêu thích</span>".to_string());
    }

    let kicker = movie
        .genres
        .first()
        .cloned()
        .unwrap_or_else(|| get_movie_category_text(movie));

    format!(
        "<button class=\"{classes}\" type=\"button\" data-movie-id=\"{id}\" data-focusable>\
        <span class=\"poster-wrap\">\
        <img class=\"poster\" src=\"{thumb}\" alt=\"{title_attr}\" loading=\"lazy\" decoding=\"async\">\
        <span class=\"poster-glow\"></span>\
        </span>\
        <span class=\"movie-body\">\
        <span class=\"movie-kicker\">{kicker}</span>\
        <span class=\"movie-title\">{title}</span>\
        <span class=\"movie-desc\">{desc}</span>\
        <span class=\"movie-stat\"><strong>{rating:.1}</strong>/10 · {ep_summary}</span>\
        <span class=\"badge-line\">{badges}</span>\
        <span class=\"hover-cta\">Xem ngay</span>\
        </span></button>",
        id = escape_attr(&movie.id),
        thumb = escape_attr(&movie.thumbnail),
        title_attr = escape_attr(&movie.title),
        kicker = escape_html(&kicker),
        title = escape_html(&movie.title),
        desc = escape_html(&movie.description),
        ep_summary = escape_html(&format_episode_summary(movie)),
        badges = badges.into_iter().take(5).collect::<String>(),
    )
}

pub fn render_continue_card_html(movie: &Movie, progress: Option<&MovieProgress>) -> String {
    let width = get_progress_width(progress);
    let ep_label = progress
        .and_then(|p| {
            movie
                .seasons
                .get(p.season_index)
                .and_then(|s| s.episodes.get(p.episode_index))
                .map(|e| e.title.as_str())
        })
        .unwrap_or("Đang xem");
    let prog_text = get_progress_text(progress);
    let thumb = if !movie.banner.is_empty() {
        &movie.banner
    } else {
        &movie.thumbnail
    };
    format!(
        "<button class=\"continue-card\" type=\"button\" data-movie-id=\"{id}\" data-focusable>\
        <span class=\"continue-thumb-wrap\">\
        <img class=\"continue-thumb\" src=\"{thumb}\" alt=\"{title_attr}\" loading=\"lazy\" decoding=\"async\">\
        <span class=\"continue-progress\" style=\"width:{width}%\"></span>\
        </span>\
        <span class=\"continue-info\">\
        <strong>{title}</strong>\
        <span>{sub}</span>\
        </span></button>",
        id = escape_attr(&movie.id),
        thumb = escape_attr(thumb),
        title_attr = escape_attr(&movie.title),
        title = escape_html(&movie.title),
        sub = escape_html(&format!("{ep_label} · {prog_text}")),
    )
}

pub fn render_detail_meta_html(movie: &Movie, ratings: &HashMap<String, u8>) -> String {
    let status = if movie.status.is_empty() {
        "Hoàn thành"
    } else {
        &movie.status
    };
    let country = if movie.country.is_empty() {
        "Đang cập nhật"
    } else {
        &movie.country
    };
    let year = movie
        .year
        .map(|y| y.to_string())
        .unwrap_or_else(|| "N/A".to_string());
    let mut out = format!(
        "<span class=\"badge\">{status}</span>\
        <span class=\"badge\">{country}</span>\
        <span class=\"badge\">{year}</span>\
        <span class=\"badge\">{ep_summary}</span>\
        <span class=\"badge rating-badge\">{rating:.1}/10</span>",
        status = escape_html(status),
        country = escape_html(country),
        year = escape_html(&year),
        ep_summary = escape_html(&format_episode_summary(movie)),
        rating = get_display_rating(movie, ratings),
    );
    for genre in &movie.genres {
        out.push_str(&format!(
            "<span class=\"badge\">{}</span>",
            escape_html(genre)
        ));
    }
    out
}

pub fn render_rating_html(current_rating: u8) -> String {
    let mut out = String::from("<span class=\"rating-label\">Đánh giá của bạn</span><div class=\"rating-buttons\">");
    for value in 1..=10u8 {
        let cls = if current_rating == value {
            " active"
        } else {
            ""
        };
        out.push_str(&format!(
            "<button class=\"rating-button{cls}\" type=\"button\" data-rating=\"{value}\" data-focusable>{value}</button>"
        ));
    }
    out.push_str("</div>");
    out
}

pub fn render_season_options_html(movie: &Movie) -> String {
    movie
        .seasons
        .iter()
        .enumerate()
        .map(|(idx, s)| {
            format!(
                "<option value=\"{idx}\">{name} ({len} tập)</option>",
                name = escape_html(&s.name),
                len = s.episodes.len()
            )
        })
        .collect()
}

pub fn render_season_tabs_html(movie: &Movie, active_season: usize) -> String {
    if movie.seasons.len() <= 1 {
        return String::new();
    }
    movie
        .seasons
        .iter()
        .enumerate()
        .map(|(idx, season)| {
            let info = get_season_presentation(&season.name);
            let is_active = idx == active_season;
            let num = format!("{:02}", idx + 1);
            let kind = if season.episodes.len() == 1 {
                "Phim điện ảnh"
            } else {
                info.kind.as_str()
            };
            let ep_text = if season.episodes.len() == 1 {
                "1 phim".to_string()
            } else {
                format!("{} tập", season.episodes.len())
            };
            let lang_text = if !info.year.is_empty() {
                format!("{} · {}", info.year, info.language)
            } else {
                info.language.clone()
            };
            format!(
                "<button class=\"season-button season-card{cls}\" type=\"button\" data-season-index=\"{idx}\" data-focusable aria-pressed=\"{is_active}\" title=\"{full}\">\
                <span class=\"season-card-top\">\
                <span class=\"season-index\">Phần {num}</span>\
                <span class=\"season-kind\">{kind}</span>\
                </span>\
                <strong class=\"season-card-title\">{title}</strong>\
                <span class=\"season-card-bottom\">\
                <span>{lang}</span>\
                <strong>{ep_text}</strong>\
                </span></button>",
                cls = if is_active { " active" } else { "" },
                full = escape_attr(&season.name),
                kind = escape_html(kind),
                title = escape_html(&info.title),
                lang = escape_html(&lang_text),
            )
        })
        .collect()
}

pub fn render_episode_page_options(total_episodes: usize, prefix: &str) -> String {
    let total_pages = total_episodes.div_ceil(EPISODE_PAGE_SIZE).max(1);
    (0..total_pages)
        .map(|p| {
            let from = p * EPISODE_PAGE_SIZE + 1;
            let to = total_episodes.min(from + EPISODE_PAGE_SIZE - 1);
            format!("<option value=\"{p}\">{prefix}{from}–{to}</option>")
        })
        .collect()
}

pub fn render_detail_episodes_html(
    movie: &Movie,
    season_index: usize,
    active_episode: usize,
    page: usize,
    progress: Option<&MovieProgress>,
) -> String {
    let Some(season) = movie.seasons.get(season_index) else {
        return String::new();
    };
    let first = page * EPISODE_PAGE_SIZE;
    let last = season.episodes.len().min(first + EPISODE_PAGE_SIZE);
    if first >= last {
        return String::new();
    }
    season.episodes[first..last]
        .iter()
        .enumerate()
        .map(|(offset, ep)| {
            let idx = first + offset;
            let current_cls = if idx == active_episode { " current" } else { "" };
            let status = get_episode_status(movie, progress, season_index, idx);
            let watched_cls = if status == "Đã xem" { " watched" } else { "" };
            let pct = get_episode_progress(movie, progress, season_index, idx);
            let hidden_attr = if pct > 0 { "" } else { " hidden" };
            format!(
                "<button class=\"episode-button{current_cls}{watched_cls}\" type=\"button\" data-season-index=\"{season_index}\" data-episode-index=\"{idx}\" data-focusable>\
                <strong>{title}</strong>\
                <small class=\"episode-status-label\">{status}</small>\
                <span class=\"episode-progress\"{hidden_attr}><i style=\"width:{pct}%\"></i></span>\
                </button>",
                title = escape_html(&readable_episode_title(Some(ep), idx)),
                status = escape_html(&status),
            )
        })
        .collect()
}

pub fn render_player_episodes_html(
    movie: &Movie,
    browse_season_index: usize,
    active_season_index: usize,
    active_episode_index: usize,
    page: usize,
    progress: Option<&MovieProgress>,
) -> String {
    let Some(season) = movie.seasons.get(browse_season_index) else {
        return String::new();
    };
    let first = page * EPISODE_PAGE_SIZE;
    let last = season.episodes.len().min(first + EPISODE_PAGE_SIZE);
    if first >= last {
        return String::new();
    }
    let thumb = if movie.thumbnail.is_empty() {
        "logo.svg"
    } else {
        &movie.thumbnail
    };
    season.episodes[first..last]
        .iter()
        .enumerate()
        .map(|(offset, ep)| {
            let idx = first + offset;
            let is_current =
                browse_season_index == active_season_index && idx == active_episode_index;
            let cls = if is_current {
                "watch-episode-button current"
            } else {
                "watch-episode-button"
            };
            let status = get_episode_status(movie, progress, browse_season_index, idx);
            let pct = get_episode_progress(movie, progress, browse_season_index, idx);
            let hidden_attr = if pct > 0 { "" } else { " hidden" };
            format!(
                "<button class=\"{cls}\" type=\"button\" data-player-season=\"{browse_season_index}\" data-player-episode=\"{idx}\" data-focusable>\
                <span class=\"watch-episode-thumb\">\
                <img src=\"{thumb}\" alt=\"\" loading=\"lazy\" decoding=\"async\">\
                <span class=\"watch-episode-number\">{num}</span></span>\
                <span class=\"watch-episode-copy\">\
                <strong>{title}</strong>\
                <span class=\"watch-episode-status\">{sub}</span>\
                <span class=\"episode-progress\"{hidden_attr}><i style=\"width:{pct}%\"></i></span>\
                </span></button>",
                thumb = escape_attr(thumb),
                num = idx + 1,
                title = escape_html(&readable_episode_title(Some(ep), idx)),
                sub = escape_html(&format!("{} · {status}", season.name)),
            )
        })
        .collect()
}

pub fn render_comments_html(comments: &[Comment]) -> String {
    if comments.is_empty() {
        return "<p class=\"empty-note\">Chưa có bình luận. Cảm nhận đầu tiên thường là hay nhất.</p>".to_string();
    }
    comments
        .iter()
        .rev()
        .map(|c| {
            format!(
                "<article class=\"comment-item\">\
                <strong>Bạn</strong>\
                <time>{time}</time>\
                <p>{body}</p>\
                </article>",
                time = escape_html(&format_date_vi(c.created_at)),
                body = escape_html(&c.body),
            )
        })
        .collect()
}

pub fn render_history_html(history: &[HistoryEntry], movies: &[Movie]) -> String {
    if history.is_empty() {
        return "<p class=\"empty-note\">Chưa có lịch sử xem.</p>".to_string();
    }
    let mut out = String::from(
        "<button class=\"ghost-button history-clear\" type=\"button\" data-clear-history data-focusable>Xóa toàn bộ lịch sử</button>",
    );
    for entry in history.iter().take(80) {
        let Some(movie) = movies.iter().find(|m| m.id == entry.movie_id) else {
            continue;
        };
        let ep_title = if entry.episode_title.is_empty() {
            "Đang xem"
        } else {
            &entry.episode_title
        };
        let ts = if entry.updated_at > 0.0 {
            entry.updated_at
        } else {
            entry.watched_at
        };
        out.push_str(&format!(
            "<article class=\"history-item\">\
            <img src=\"{thumb}\" alt=\"{title_attr}\" loading=\"lazy\" decoding=\"async\">\
            <div><strong>{title}</strong><span>{ep} · {date}</span></div>\
            <button class=\"secondary-button compact\" type=\"button\" data-open-history=\"{id}\" data-focusable>Xem tiếp</button>\
            <button class=\"ghost-button compact\" type=\"button\" data-remove-history=\"{id}\" data-focusable>Xóa phim</button>\
            </article>",
            thumb = escape_attr(&movie.thumbnail),
            title_attr = escape_attr(&movie.title),
            title = escape_html(&movie.title),
            ep = escape_html(ep_title),
            date = escape_html(&format_date_vi(ts)),
            id = escape_attr(&movie.id),
        ));
    }
    out
}

pub fn render_quick_prompts_html() -> String {
    const PROMPTS: &[&str] = &[
        "Gợi ý phim anime buồn nhưng đẹp hình ảnh",
        "Phim hành động có quái vật",
        "Phim giống Interstellar",
        "Giải thích thứ tự xem series này",
    ];
    PROMPTS
        .iter()
        .map(|p| {
            format!(
                "<button class=\"chip-button\" type=\"button\" data-prompt=\"{attr}\" data-focusable>{text}</button>",
                attr = escape_attr(p),
                text = escape_html(p),
            )
        })
        .collect()
}

pub fn build_structured_data_json(
    movie: Option<&Movie>,
    page_url: &str,
    image_url: &str,
    description: &str,
) -> String {
    let val = if let Some(m) = movie {
        let mut obj = json!({
            "@context": "https://schema.org",
            "@type": "Movie",
            "name": m.title,
            "description": description,
            "image": image_url,
            "genre": m.genres,
        });
        if !m.original_title.is_empty() {
            obj["alternateName"] = json!(m.original_title);
        }
        if let Some(y) = m.year {
            obj["datePublished"] = json!(y.to_string());
        }
        if !m.country.is_empty() {
            obj["countryOfOrigin"] = json!(m.country);
        }
        obj
    } else {
        json!({
            "@context": "https://schema.org",
            "@type": "WebSite",
            "name": "V Hub Cinema",
            "url": page_url,
            "potentialAction": {
                "@type": "SearchAction",
                "target": format!("{page_url}?q={{search_term_string}}"),
                "query-input": "required name=search_term_string"
            }
        })
    };
    val.to_string()
}
