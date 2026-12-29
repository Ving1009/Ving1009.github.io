use crate::ai::local_smart_search;
use crate::models::{
    category_id_to_name, Episode, EpisodePosition, FilterState, HistoryEntry, Movie,
    MovieProgress, RelativeEpisode, Season,
};
use crate::text::{
    create_poster_placeholder, get_season_presentation, is_embed_url, is_valid_url,
    normalize_text, repair_text, sanitize_media_url, slugify, split_list, unique_slug,
};
use serde_json::Value;
use std::collections::{HashMap, HashSet};

pub fn normalize_movies_from_value(raw: &Value, source: &str) -> Vec<Movie> {
    let Some(items) = raw.as_array() else {
        return Vec::new();
    };
    items
        .iter()
        .enumerate()
        .filter_map(|(idx, item)| normalize_movie_value(item, idx, source))
        .collect()
}

pub fn normalize_movie_value(movie: &Value, index: usize, source: &str) -> Option<Movie> {
    if !movie.is_object() {
        return None;
    }
    let raw_title = first_str(movie, &["title", "name"])
        .unwrap_or_else(|| format!("Phim {}", index + 1));
    let title = repair_text(&raw_title);
    let raw_id = first_str(movie, &["id", "slug"])
        .filter(|s| !s.trim().is_empty())
        .unwrap_or_else(|| {
            let s = slugify(&title);
            if s.is_empty() {
                format!("movie-{index}")
            } else {
                s
            }
        });
    let seasons = normalize_seasons(movie, &title);
    let genres = normalize_string_list(movie.get("genres").or_else(|| movie.get("genre")));
    let mut categories = {
        let cats = normalize_string_list(movie.get("categories"));
        if !cats.is_empty() {
            cats
        } else {
            normalize_string_list(movie.get("category"))
        }
    };
    if categories.is_empty() {
        categories = infer_categories(&genres, &seasons);
    }

    let fallback_poster = create_poster_placeholder(&title, false);
    let raw_thumb = first_str(movie, &["thumbnail", "poster", "image"]).unwrap_or_default();
    let thumbnail = sanitize_media_url(&raw_thumb, &fallback_poster);
    let raw_banner = first_str(movie, &["banner", "backdrop"]).unwrap_or_default();
    let banner = sanitize_media_url(&raw_banner, &thumbnail);

    let year = movie
        .get("year")
        .or_else(|| movie.get("releaseYear"))
        .and_then(value_to_u32)
        .or_else(|| {
            movie
                .get("release_date")
                .and_then(|v| v.as_str())
                .and_then(|s| s.get(..4))
                .and_then(|s| s.parse::<u32>().ok())
        });

    Some(Movie {
        id: slugify(&raw_id),
        title,
        original_title: repair_text(
            &first_str(movie, &["originalTitle", "original_name", "originalName"])
                .unwrap_or_default(),
        ),
        thumbnail,
        banner,
        description: repair_text(
            &first_str(movie, &["description", "overview"]).unwrap_or_default(),
        ),
        category: categories.clone(),
        categories,
        genres,
        country: repair_text(
            &first_str(movie, &["country", "nation"]).unwrap_or_else(|| "Đang cập nhật".into()),
        ),
        year,
        status: repair_text(
            &first_str(movie, &["status"]).unwrap_or_else(|| "Hoàn thành".into()),
        ),
        is_new: movie.get("isNew").and_then(|v| v.as_bool()).unwrap_or(true),
        views: movie.get("views").and_then(value_to_f64).unwrap_or(0.0),
        rating: movie
            .get("rating")
            .or_else(|| movie.get("score"))
            .and_then(value_to_f64)
            .unwrap_or(0.0),
        runtime_minutes: movie
            .get("runtimeMinutes")
            .or_else(|| movie.get("durationMinutes"))
            .or_else(|| movie.get("runtime"))
            .and_then(value_to_u64)
            .unwrap_or(0),
        updated_at: movie.get("updatedAt").and_then(value_to_f64).unwrap_or(0.0),
        source: source.to_string(),
        seasons,
    })
}

fn normalize_seasons(movie: &Value, movie_title: &str) -> Vec<Season> {
    let raw_seasons: Vec<Value> = match movie.get("seasons").and_then(|v| v.as_array()) {
        Some(arr) if !arr.is_empty() => arr.clone(),
        _ => {
            let mut single = serde_json::Map::new();
            let name = first_str(movie, &["seasonName"]).unwrap_or_else(|| "Season 1".into());
            single.insert("name".into(), Value::String(name));
            single.insert(
                "episodes".into(),
                movie
                    .get("episodes")
                    .cloned()
                    .unwrap_or_else(|| Value::Array(Vec::new())),
            );
            vec![Value::Object(single)]
        }
    };

    raw_seasons
        .iter()
        .enumerate()
        .map(|(s_idx, season)| {
            let mut episodes: Vec<Episode> = season
                .get("episodes")
                .and_then(|v| v.as_array())
                .map(|arr| {
                    arr.iter()
                        .enumerate()
                        .map(|(e_idx, ep)| {
                            let raw_url = first_str(ep, &["videoUrl", "embedUrl", "url"])
                                .unwrap_or_default();
                            let trimmed = raw_url.trim();
                            Episode {
                                id: first_str(ep, &["id"])
                                    .unwrap_or_else(|| format!("s{}e{}", s_idx + 1, e_idx + 1)),
                                title: repair_text(
                                    &first_str(ep, &["title", "name"])
                                        .unwrap_or_else(|| format!("Tập {}", e_idx + 1)),
                                ),
                                video_url: if is_valid_url(trimmed) {
                                    trimmed.to_string()
                                } else {
                                    String::new()
                                },
                                duration_seconds: ep
                                    .get("durationSeconds")
                                    .or_else(|| ep.get("duration"))
                                    .and_then(value_to_u64)
                                    .unwrap_or(0),
                            }
                        })
                        .collect()
                })
                .unwrap_or_default();

            if episodes.is_empty() {
                if let Some(url) = first_str(movie, &["videoUrl"]) {
                    let trimmed = url.trim();
                    if is_valid_url(trimmed) {
                        episodes.push(Episode {
                            id: "movie".to_string(),
                            title: movie_title.to_string(),
                            video_url: trimmed.to_string(),
                            duration_seconds: movie
                                .get("durationSeconds")
                                .and_then(value_to_u64)
                                .unwrap_or(0),
                        });
                    }
                }
            }

            let name = first_str(season, &["name"])
                .unwrap_or_else(|| format!("Mùa {}", s_idx + 1));
            Season {
                name: repair_text(&name),
                episodes,
            }
        })
        .collect()
}

pub fn infer_categories(genres: &[String], seasons: &[Season]) -> Vec<String> {
    let ep_count: usize = seasons.iter().map(|s| s.episodes.len()).sum();
    let mut cats = vec![if ep_count > 1 {
        "Phim bộ".to_string()
    } else {
        "Phim lẻ".to_string()
    }];
    let is_anim = genres.iter().any(|g| {
        let n = normalize_text(g);
        n.contains("anime") || n.contains("hoat hinh") || n.contains("animation")
    });
    if is_anim {
        cats.push("Hoạt hình".to_string());
    }
    cats
}

pub fn merge_movies(base: &[Movie], imported: &[Movie]) -> Vec<Movie> {
    let mut used = HashSet::new();
    let mut merged = Vec::with_capacity(base.len() + imported.len());
    for movie in base.iter().chain(imported.iter()) {
        if !used.contains(&movie.id) {
            used.insert(movie.id.clone());
            merged.push(movie.clone());
        } else {
            let mut copy = movie.clone();
            copy.id = unique_slug(&movie.id, &used);
            used.insert(copy.id.clone());
            merged.push(copy);
        }
    }
    merged
}

pub fn is_single_film(movie: &Movie) -> bool {
    if movie.seasons.is_empty() {
        return false;
    }
    let mut base_titles = HashSet::new();
    let every_single = movie.seasons.iter().all(|season| {
        let info = get_season_presentation(&season.name);
        base_titles.insert(info.base_title);
        season.episodes.len() <= 1
    });
    every_single && base_titles.len() == 1
}

pub fn get_logical_episode_count(movie: &Movie) -> usize {
    if movie.seasons.is_empty() {
        return 0;
    }
    let mut max_by_part: HashMap<String, usize> = HashMap::new();
    for season in &movie.seasons {
        let info = get_season_presentation(&season.name);
        let entry = max_by_part.entry(info.base_title).or_insert(0);
        if season.episodes.len() > *entry {
            *entry = season.episodes.len();
        }
    }
    max_by_part.values().sum()
}

pub fn format_episode_summary(movie: &Movie) -> String {
    if is_single_film(movie) {
        if movie.seasons.len() > 1 {
            format!("Phim lẻ · {} bản", movie.seasons.len())
        } else {
            "Phim lẻ".to_string()
        }
    } else {
        format!("{} tập", get_logical_episode_count(movie))
    }
}

pub fn get_relative_episode(
    movie: &Movie,
    season_index: usize,
    episode_index: usize,
    offset: isize,
) -> Option<RelativeEpisode> {
    if movie.seasons.is_empty() || offset == 0 {
        return None;
    }
    let step: isize = if offset > 0 { 1 } else { -1 };
    let current_season = movie.seasons.get(season_index)?;
    let next_ep = episode_index as isize + step;
    if next_ep >= 0 && (next_ep as usize) < current_season.episodes.len() {
        return Some(RelativeEpisode {
            season_index,
            episode_index: next_ep as usize,
        });
    }

    // Group seasons by part (base_title) preserving first-seen order.
    struct GroupItem {
        season_index: usize,
        language: String,
    }
    struct PartGroup {
        key: String,
        items: Vec<GroupItem>,
    }

    let mut groups: Vec<PartGroup> = Vec::new();
    for (idx, season) in movie.seasons.iter().enumerate() {
        if season.episodes.is_empty() {
            continue;
        }
        let info = get_season_presentation(&season.name);
        let item = GroupItem {
            season_index: idx,
            language: normalize_text(&info.language),
        };
        if let Some(group) = groups.iter_mut().find(|g| g.key == info.base_title) {
            group.items.push(item);
        } else {
            groups.push(PartGroup {
                key: info.base_title,
                items: vec![item],
            });
        }
    }

    let current_info = get_season_presentation(&current_season.name);
    let current_lang = normalize_text(&current_info.language);
    let current_group_idx = groups.iter().position(|g| g.key == current_info.base_title)?;
    let target_group_idx = current_group_idx as isize + step;
    if target_group_idx < 0 || (target_group_idx as usize) >= groups.len() {
        return None;
    }
    let target_group = &groups[target_group_idx as usize];
    let target_item = target_group
        .items
        .iter()
        .find(|item| item.language == current_lang)
        .or_else(|| target_group.items.first())?;

    let target_season = movie.seasons.get(target_item.season_index)?;
    let target_ep_idx = if step > 0 {
        0
    } else {
        target_season.episodes.len().saturating_sub(1)
    };

    Some(RelativeEpisode {
        season_index: target_item.season_index,
        episode_index: target_ep_idx,
    })
}

pub fn episode_key(season_index: usize, episode_index: usize) -> String {
    format!("s{season_index}e{episode_index}")
}

pub fn get_saved_episode_position(
    progress: &MovieProgress,
    season_index: usize,
    episode_index: usize,
) -> Option<EpisodePosition> {
    let key = episode_key(season_index, episode_index);
    if let Some(pos) = progress.episode_positions.get(&key) {
        if pos.duration > 0 {
            return Some(pos.clone());
        }
    }
    if progress.episode_positions.is_empty()
        && progress.season_index == season_index
        && progress.episode_index == episode_index
        && progress.duration > 0
    {
        return Some(EpisodePosition {
            current_time: progress.current_time,
            duration: progress.duration,
            updated_at: progress.updated_at,
        });
    }
    None
}

pub fn get_episode_source(movie: &Movie, season_index: usize, episode_index: usize) -> &str {
    movie
        .seasons
        .get(season_index)
        .and_then(|s| s.episodes.get(episode_index))
        .map(|e| e.video_url.as_str())
        .unwrap_or("")
}

pub fn get_episode_progress(
    movie: &Movie,
    progress: Option<&MovieProgress>,
    season_index: usize,
    episode_index: usize,
) -> u8 {
    let Some(p) = progress else { return 0 };
    let key = episode_key(season_index, episode_index);
    if p.watched.get(&key).copied().unwrap_or(false) {
        return 100;
    }
    if is_embed_url(get_episode_source(movie, season_index, episode_index)) {
        return 0;
    }
    let Some(pos) = get_saved_episode_position(p, season_index, episode_index) else {
        return 0;
    };
    if pos.duration == 0 {
        return 0;
    }
    ((pos.current_time * 100) / pos.duration).min(99) as u8
}

pub fn get_episode_status(
    movie: &Movie,
    progress: Option<&MovieProgress>,
    season_index: usize,
    episode_index: usize,
) -> String {
    let Some(p) = progress else {
        return "Chưa xem".to_string();
    };
    let key = episode_key(season_index, episode_index);
    if p.watched.get(&key).copied().unwrap_or(false) {
        return "Đã xem".to_string();
    }
    let pct = get_episode_progress(movie, Some(p), season_index, episode_index);
    if pct > 0 {
        return format!("Đang xem · {pct}%");
    }
    if p.season_index == season_index && p.episode_index == episode_index {
        "Đã mở".to_string()
    } else {
        "Chưa xem".to_string()
    }
}

pub fn get_progress_width(progress: Option<&MovieProgress>) -> u8 {
    let Some(p) = progress else { return 0 };
    let key = episode_key(p.season_index, p.episode_index);
    if p.watched.get(&key).copied().unwrap_or(false) {
        return 100;
    }
    if p.source_type == "embed" {
        return 0;
    }
    let Some(pos) = get_saved_episode_position(p, p.season_index, p.episode_index) else {
        return 0;
    };
    if pos.duration == 0 {
        return 0;
    }
    ((pos.current_time * 100) / pos.duration).min(99) as u8
}

pub fn get_progress_text(progress: Option<&MovieProgress>) -> String {
    let w = get_progress_width(progress);
    if w >= 100 {
        "Đã xem".to_string()
    } else if w > 0 {
        format!("{w}% đã xem")
    } else {
        "Đang xem".to_string()
    }
}

pub fn get_watched_episode_count(movie: &Movie, progress: Option<&MovieProgress>) -> usize {
    let Some(p) = progress else { return 0 };
    let mut count = 0usize;
    for (s_idx, season) in movie.seasons.iter().enumerate() {
        for e_idx in 0..season.episodes.len() {
            if p.watched
                .get(&episode_key(s_idx, e_idx))
                .copied()
                .unwrap_or(false)
            {
                count += 1;
            }
        }
    }
    count.min(get_logical_episode_count(movie))
}

pub fn get_display_rating(movie: &Movie, ratings: &HashMap<String, u8>) -> f64 {
    if let Some(&r) = ratings.get(&movie.id) {
        r as f64
    } else if movie.rating > 0.0 {
        movie.rating
    } else {
        7.6
    }
}

pub fn trending_score(
    movie: &Movie,
    progress: &HashMap<String, MovieProgress>,
    favorites: &[String],
    ratings: &HashMap<String, u8>,
) -> f64 {
    let fav_boost = if favorites.iter().any(|id| id == &movie.id) {
        12.0
    } else {
        0.0
    };
    let prog = progress.get(&movie.id);
    let watch_boost = if prog.is_some() {
        8.0 + (get_watched_episode_count(movie, prog) as f64 * 2.0).min(14.0)
    } else {
        0.0
    };
    let rating_boost = get_display_rating(movie, ratings) * 1.5;
    let recency_boost = if movie.is_new || movie.source == "imported" {
        4.0
    } else {
        0.0
    };
    fav_boost + watch_boost + rating_boost + recency_boost + movie.views
}

pub fn get_movie_categories(movie: &Movie) -> &[String] {
    if !movie.categories.is_empty() {
        &movie.categories
    } else {
        &movie.category
    }
}

pub fn get_movie_category_text(movie: &Movie) -> String {
    let cats = get_movie_categories(movie);
    if cats.is_empty() {
        "Phim".to_string()
    } else {
        cats.join(" · ")
    }
}

pub fn get_continue_movies<'a>(
    movies: &'a [Movie],
    progress: &HashMap<String, MovieProgress>,
) -> Vec<&'a Movie> {
    let mut list: Vec<&'a Movie> = movies
        .iter()
        .filter(|m| progress.contains_key(&m.id))
        .collect();
    list.sort_by(|a, b| {
        let ua = progress.get(&a.id).map(|p| p.updated_at).unwrap_or(0.0);
        let ub = progress.get(&b.id).map(|p| p.updated_at).unwrap_or(0.0);
        ub.total_cmp(&ua)
    });
    list
}

pub fn get_trending_movies<'a>(
    movies: &'a [Movie],
    progress: &HashMap<String, MovieProgress>,
    favorites: &[String],
    ratings: &HashMap<String, u8>,
) -> Vec<&'a Movie> {
    let mut list: Vec<&'a Movie> = movies.iter().collect();
    list.sort_by(|a, b| {
        let sa = trending_score(a, progress, favorites, ratings);
        let sb = trending_score(b, progress, favorites, ratings);
        sb.total_cmp(&sa)
            .then_with(|| normalize_text(&a.title).cmp(&normalize_text(&b.title)))
    });
    list
}

pub fn get_category_movies<'a>(
    movies: &'a [Movie],
    category_id: &str,
    progress: &HashMap<String, MovieProgress>,
    favorites: &[String],
    ratings: &HashMap<String, u8>,
) -> Vec<&'a Movie> {
    match category_id {
        "new" => movies
            .iter()
            .filter(|m| m.is_new || m.source == "imported")
            .collect(),
        "trending" => get_trending_movies(movies, progress, favorites, ratings),
        "favorites" => movies
            .iter()
            .filter(|m| favorites.iter().any(|id| id == &m.id))
            .collect(),
        "continue" => get_continue_movies(movies, progress),
        other => {
            if let Some(name) = category_id_to_name(other) {
                movies
                    .iter()
                    .filter(|m| get_movie_categories(m).iter().any(|c| c == name))
                    .collect()
            } else {
                movies.iter().collect()
            }
        }
    }
}

pub fn get_filtered_movies<'a>(
    movies: &'a [Movie],
    active_category: &str,
    filters: &FilterState,
    smart_ids: Option<&[String]>,
    progress: &HashMap<String, MovieProgress>,
    favorites: &[String],
    history: &[HistoryEntry],
    ratings: &HashMap<String, u8>,
) -> Vec<&'a Movie> {
    let mut list = get_category_movies(movies, active_category, progress, favorites, ratings);
    let query = filters.query.trim();

    if let Some(ids) = smart_ids {
        let allowed: HashSet<&str> = list.iter().map(|m| m.id.as_str()).collect();
        list = ids
            .iter()
            .filter(|id| allowed.contains(id.as_str()))
            .filter_map(|id| movies.iter().find(|m| &m.id == id))
            .collect();
    } else if !query.is_empty() {
        let owned: Vec<Movie> = list.iter().map(|m| (*m).clone()).collect();
        let (matched_ids, _) = local_smart_search(query, &owned, ratings, history, favorites);
        list = matched_ids
            .iter()
            .filter_map(|id| movies.iter().find(|m| &m.id == id))
            .collect();
    }

    list.retain(|movie| {
        let single = is_single_film(movie);
        let ep_count = get_logical_episode_count(movie);
        let matches_ep = match filters.episode_mode.as_str() {
            "single" => single,
            "short" => !single && (1..=12).contains(&ep_count),
            "medium" => !single && (13..=30).contains(&ep_count),
            "long" => !single && ep_count > 30,
            _ => true,
        };
        let matches_genre =
            filters.genre == "all" || movie.genres.iter().any(|g| g == &filters.genre);
        let matches_year = filters.year == "all"
            || movie
                .year
                .map(|y| y.to_string() == filters.year)
                .unwrap_or(false);
        let matches_country = filters.country == "all" || movie.country == filters.country;
        let matches_status = filters.status == "all" || movie.status == filters.status;
        matches_genre && matches_year && matches_country && matches_status && matches_ep
    });

    match filters.sort.as_str() {
        "trending" => list.sort_by(|a, b| {
            trending_score(b, progress, favorites, ratings)
                .total_cmp(&trending_score(a, progress, favorites, ratings))
        }),
        "recent" => list.sort_by(|a, b| {
            let ka = if a.updated_at > 0.0 {
                a.updated_at
            } else {
                a.year.unwrap_or(0) as f64
            };
            let kb = if b.updated_at > 0.0 {
                b.updated_at
            } else {
                b.year.unwrap_or(0) as f64
            };
            kb.total_cmp(&ka)
        }),
        "year-desc" => list.sort_by(|a, b| {
            b.year
                .unwrap_or(0)
                .cmp(&a.year.unwrap_or(0))
                .then_with(|| normalize_text(&a.title).cmp(&normalize_text(&b.title)))
        }),
        "title-asc" => {
            list.sort_by(|a, b| normalize_text(&a.title).cmp(&normalize_text(&b.title)))
        }
        "rating-desc" => list.sort_by(|a, b| {
            get_display_rating(b, ratings).total_cmp(&get_display_rating(a, ratings))
        }),
        "episodes-desc" => list.sort_by(|a, b| {
            get_logical_episode_count(b)
                .cmp(&get_logical_episode_count(a))
                .then_with(|| normalize_text(&a.title).cmp(&normalize_text(&b.title)))
        }),
        _ => {}
    }

    list
}

pub fn shared_genre_count(a: &Movie, b: &Movie) -> usize {
    let set: HashSet<String> = a.genres.iter().map(|g| normalize_text(g)).collect();
    b.genres
        .iter()
        .filter(|g| set.contains(&normalize_text(g)))
        .count()
}

pub fn validate_movie_batch(raw_movies: &[Value], existing: &[Movie]) -> Result<(), Vec<String>> {
    let mut errors = Vec::new();
    let existing_ids: HashSet<&str> = existing.iter().map(|m| m.id.as_str()).collect();
    let mut batch_ids: HashSet<String> = HashSet::new();

    for (idx, raw) in raw_movies.iter().enumerate() {
        let label = format!("Phim #{}", idx + 1);
        let title = repair_text(&first_str(raw, &["title"]).unwrap_or_default());
        let id = first_str(raw, &["id"])
            .map(|s| slugify(&s))
            .unwrap_or_else(|| slugify(&title));

        if title.trim().is_empty() {
            errors.push(format!("{label}: thiếu tên phim."));
        }
        let thumb = first_str(raw, &["thumbnail"]).unwrap_or_default();
        if !is_valid_url(&thumb) {
            errors.push(format!("{label}: thumbnail không hợp lệ."));
        }
        if let Some(banner) = first_str(raw, &["banner"]) {
            if !banner.trim().is_empty() && !is_valid_url(&banner) {
                errors.push(format!("{label}: banner không hợp lệ."));
            }
        }
        if first_str(raw, &["description"])
            .map(|s| s.trim().is_empty())
            .unwrap_or(true)
        {
            errors.push(format!("{label}: thiếu mô tả."));
        }

        let episodes = collect_raw_episodes(raw);
        if episodes.is_empty() {
            errors.push(format!("{label}: thiếu danh sách tập."));
        }
        for (e_idx, ep) in episodes.iter().enumerate() {
            let url = first_str(ep, &["videoUrl", "embedUrl", "url"]).unwrap_or_default();
            if !is_valid_url(&url) {
                errors.push(format!(
                    "{label} tập {}: link nhúng không hợp lệ.",
                    e_idx + 1
                ));
            }
        }
        if !id.is_empty() && (existing_ids.contains(id.as_str()) || batch_ids.contains(&id)) {
            errors.push(format!("{label}: trùng slug/id {id}."));
        }
        batch_ids.insert(id);
    }

    if errors.is_empty() {
        Ok(())
    } else {
        Err(errors)
    }
}

fn collect_raw_episodes(raw: &Value) -> Vec<&Value> {
    if let Some(arr) = raw.get("episodes").and_then(|v| v.as_array()) {
        return arr.iter().collect();
    }
    let mut list = Vec::new();
    if let Some(seasons) = raw.get("seasons").and_then(|v| v.as_array()) {
        for s in seasons {
            if let Some(eps) = s.get("episodes").and_then(|v| v.as_array()) {
                list.extend(eps.iter());
            }
        }
    }
    list
}

fn first_str(obj: &Value, keys: &[&str]) -> Option<String> {
    for key in keys {
        if let Some(val) = obj.get(*key) {
            if let Some(s) = val.as_str() {
                if !s.is_empty() {
                    return Some(s.to_string());
                }
            } else if val.is_number() {
                return Some(val.to_string());
            }
        }
    }
    None
}

fn normalize_string_list(val: Option<&Value>) -> Vec<String> {
    match val {
        Some(Value::Array(arr)) => arr
            .iter()
            .filter_map(|v| v.as_str())
            .map(|s| repair_text(s.trim()))
            .filter(|s| !s.is_empty())
            .collect(),
        Some(Value::String(s)) => split_list(s),
        _ => Vec::new(),
    }
}

fn value_to_u32(v: &Value) -> Option<u32> {
    v.as_u64()
        .and_then(|n| u32::try_from(n).ok())
        .or_else(|| v.as_str().and_then(|s| s.trim().parse::<u32>().ok()))
}

fn value_to_u64(v: &Value) -> Option<u64> {
    v.as_u64()
        .or_else(|| v.as_f64().map(|n| n.max(0.0) as u64))
        .or_else(|| v.as_str().and_then(|s| s.trim().parse::<u64>().ok()))
}

fn value_to_f64(v: &Value) -> Option<f64> {
    v.as_f64()
        .or_else(|| v.as_str().and_then(|s| s.trim().parse::<f64>().ok()))
}
