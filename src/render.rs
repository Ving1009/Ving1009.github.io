use crate::catalog::{
    format_episode_summary, get_category_movies, get_display_rating, get_episode_progress,
    get_episode_status, get_logical_episode_count, get_movie_category_text, get_progress_text,
    get_progress_width, get_watched_episode_count,
};
use crate::dom::format_date_vi;
use crate::icons;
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
    let mut out = String::from("<div class=\"nav-button-list\">");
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

pub fn render_hero_html(
    movie: &Movie,
    progress: Option<&MovieProgress>,
    ratings: &HashMap<String, u8>,
    featured_index: usize,
    featured_total: usize,
) -> String {
    let rating = get_display_rating(movie, ratings);
    let mut meta = vec![format!(
        "<span class=\"hero-pill hero-pill-rating\">{star}{rating:.1}</span>",
        star = icons::STAR_SOLID
    )];
    if let Some(year) = movie.year {
        meta.push(format!("<span class=\"hero-pill\">{year}</span>"));
    }
    if !movie.country.is_empty() {
        meta.push(format!(
            "<span class=\"hero-pill\">{}</span>",
            escape_html(&movie.country)
        ));
    }
    meta.push(format!(
        "<span class=\"hero-pill\">{}</span>",
        escape_html(&format_episode_summary(movie))
    ));
    for g in movie.genres.iter().take(2) {
        meta.push(format!(
            "<span class=\"hero-pill\">{}</span>",
            escape_html(g)
        ));
    }

    let desc = if movie.description.is_empty() {
        "Lựa chọn nổi bật trong thư viện V Hub Cinema."
    } else {
        &movie.description
    };
    let play_label = if progress.is_some() {
        "Tiếp tục xem"
    } else {
        "Xem ngay"
    };

    let nav_controls = if featured_total > 1 {
        let dots: String = (0..featured_total)
            .map(|i| {
                format!(
                    "<button class=\"hero-dot{cls}\" type=\"button\" data-hero-index=\"{i}\" aria-label=\"Phim nổi bật số {n}\" aria-pressed=\"{act}\" data-focusable></button>",
                    cls = if i == featured_index { " active" } else { "" },
                    n = i + 1,
                    act = i == featured_index,
                )
            })
            .collect();
        format!(
            "<div class=\"hero-switcher\" aria-label=\"Chuyển phim nổi bật\">\
            <button class=\"hero-arrow\" type=\"button\" data-hero-step=\"-1\" aria-label=\"Phim nổi bật trước\" data-focusable>{prev}</button>\
            <div class=\"hero-dots\">{dots}</div>\
            <button class=\"hero-arrow\" type=\"button\" data-hero-step=\"1\" aria-label=\"Phim nổi bật tiếp theo\" data-focusable>{next}</button>\
            </div>",
            prev = icons::CHEVRON_LEFT,
            next = icons::CHEVRON_RIGHT,
        )
    } else {
        String::new()
    };

    format!(
        "<div class=\"hero-inner\">\
        <div class=\"hero-copy\">\
        <span class=\"hero-eyebrow\">PHIM NỔI BẬT · V HUB CINEMA</span>\
        <h2>{title}</h2>\
        <div class=\"hero-meta\">{meta}</div>\
        <p class=\"hero-synopsis\">{desc}</p>\
        <div class=\"hero-actions\">\
        <button class=\"primary-button hero-cta\" type=\"button\" data-hero-play=\"{id}\" data-focusable>{play}<span>{play_label}</span></button>\
        <button class=\"secondary-button hero-cta-secondary\" type=\"button\" data-hero-detail=\"{id}\" data-focusable>{info}<span>Chi tiết phim</span></button>\
        </div>\
        </div>\
        {nav_controls}\
        </div>",
        title = escape_html(&movie.title),
        meta = meta.join(""),
        desc = escape_html(desc),
        id = escape_attr(&movie.id),
        play = icons::PLAY_SOLID,
        info = icons::INFO,
    )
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
    let is_fav = favorites.iter().any(|id| id == &movie.id);
    let prog_pct = get_progress_width(prog);
    let classes = if variant == "row" {
        "movie-card row-card"
    } else {
        "movie-card"
    };

    let kicker = movie
        .genres
        .first()
        .cloned()
        .unwrap_or_else(|| get_movie_category_text(movie));
    let year_str = movie
        .year
        .map(|y| format!(" · {y}"))
        .unwrap_or_default();

    let fav_badge = if is_fav {
        format!(
            "<span class=\"card-fav-indicator\" aria-label=\"Đã yêu thích\">{heart}</span>",
            heart = icons::HEART_SOLID
        )
    } else {
        String::new()
    };

    let progress_bar = if prog_pct > 0 || watched_count > 0 {
        let width = if prog_pct > 0 {
            prog_pct
        } else {
            ((watched_count * 100) / ep_count.max(1)).min(100) as u8
        };
        format!("<span class=\"card-progress\"><i style=\"width:{width}%\"></i></span>")
    } else {
        String::new()
    };

    format!(
        "<button class=\"{classes}\" type=\"button\" data-movie-id=\"{id}\" data-focusable>\
        <span class=\"poster-wrap\">\
        <img class=\"poster\" src=\"{thumb}\" alt=\"{title_attr}\" loading=\"lazy\" decoding=\"async\">\
        <span class=\"poster-scrim\"></span>\
        <span class=\"card-top-badges\">\
        <span class=\"card-rating\">{star}{rating:.1}</span>\
        {fav_badge}\
        </span>\
        <span class=\"card-ep-badge\">{ep_summary}</span>\
        <span class=\"card-play-overlay\" aria-hidden=\"true\">{play}</span>\
        {progress_bar}\
        </span>\
        <span class=\"movie-body\">\
        <span class=\"movie-title\">{title}</span>\
        <span class=\"movie-sub\">{kicker}{year_str}</span>\
        </span></button>",
        id = escape_attr(&movie.id),
        thumb = escape_attr(&movie.thumbnail),
        title_attr = escape_attr(&movie.title),
        star = icons::STAR_SOLID,
        play = icons::PLAY_SOLID,
        ep_summary = escape_html(&format_episode_summary(movie)),
        title = escape_html(&movie.title),
        kicker = escape_html(&kicker),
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
        <span class=\"continue-scrim\"></span>\
        <span class=\"continue-play-badge\" aria-hidden=\"true\">{play}</span>\
        <span class=\"continue-progress-track\"><i style=\"width:{w}%\"></i></span>\
        </span>\
        <span class=\"continue-info\">\
        <strong>{title}</strong>\
        <span>{sub}</span>\
        </span></button>",
        id = escape_attr(&movie.id),
        thumb = escape_attr(thumb),
        title_attr = escape_attr(&movie.title),
        play = icons::PLAY_SOLID,
        w = width.max(6),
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
        "<span class=\"badge badge-rating\">{star}{rating:.1}/10</span>\
        <span class=\"badge\">{year}</span>\
        <span class=\"badge\">{country}</span>\
        <span class=\"badge\">{ep_summary}</span>\
        <span class=\"badge\">{status}</span>",
        star = icons::STAR_SOLID,
        rating = get_display_rating(movie, ratings),
        year = escape_html(&year),
        country = escape_html(country),
        ep_summary = escape_html(&format_episode_summary(movie)),
        status = escape_html(status),
    );
    for genre in &movie.genres {
        out.push_str(&format!(
            "<span class=\"badge badge-genre\">{}</span>",
            escape_html(genre)
        ));
    }
    out
}

pub fn render_rating_html(current_rating: u8) -> String {
    let mut out = String::from(
        "<span class=\"rating-label\">Đánh giá của bạn</span><div class=\"rating-buttons\">",
    );
    for value in 1..=10u8 {
        let cls = if current_rating == value {
            " active"
        } else {
            ""
        };
        out.push_str(&format!(
            "<button class=\"rating-button{cls}\" type=\"button\" data-rating=\"{value}\" aria-pressed=\"{act}\" data-focusable>{value}</button>",
            act = current_rating == value,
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
                "<button class=\"season-card{cls}\" type=\"button\" data-season-index=\"{idx}\" data-focusable aria-pressed=\"{is_active}\" title=\"{full}\">\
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
        "logo.png"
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
        return "<p class=\"empty-note\">Chưa có ghi chú hay bình luận nào.</p>".to_string();
    }
    comments
        .iter()
        .rev()
        .map(|c| {
            format!(
                "<article class=\"comment-item\">\
                <div class=\"comment-meta\"><strong>Bạn</strong><time>{time}</time></div>\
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
    let mut out = format!(
        "<button class=\"ghost-button compact history-clear\" type=\"button\" data-clear-history data-focusable>{trash}<span>Xóa toàn bộ lịch sử</span></button>",
        trash = icons::TRASH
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
            <div class=\"history-copy\"><strong>{title}</strong><span>{ep} · {date}</span></div>\
            <div class=\"history-actions\">\
            <button class=\"secondary-button compact\" type=\"button\" data-open-history=\"{id}\" data-focusable>Xem tiếp</button>\
            <button class=\"icon-button compact-icon\" type=\"button\" data-remove-history=\"{id}\" aria-label=\"Xóa {title_attr} khỏi lịch sử\" data-focusable>{trash}</button>\
            </div></article>",
            thumb = escape_attr(&movie.thumbnail),
            title_attr = escape_attr(&movie.title),
            title = escape_html(&movie.title),
            ep = escape_html(ep_title),
            date = escape_html(&format_date_vi(ts)),
            id = escape_attr(&movie.id),
            trash = icons::TRASH,
        ));
    }
    out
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
