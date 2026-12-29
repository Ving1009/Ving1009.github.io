pub mod ai;
pub mod catalog;
pub mod models;
pub mod movies_data;
pub mod text;

#[cfg(target_arch = "wasm32")]
mod app;
#[cfg(target_arch = "wasm32")]
mod dom;
#[cfg(target_arch = "wasm32")]
mod groq;
#[cfg(target_arch = "wasm32")]
mod remote;
#[cfg(target_arch = "wasm32")]
mod render;
#[cfg(target_arch = "wasm32")]
mod storage;
#[cfg(target_arch = "wasm32")]
mod styles;
#[cfg(target_arch = "wasm32")]
mod template;

#[cfg(target_arch = "wasm32")]
use wasm_bindgen::prelude::*;

#[cfg(target_arch = "wasm32")]
#[wasm_bindgen(start)]
pub fn start() {
    std::panic::set_hook(Box::new(|info| {
        web_sys::console::error_1(&JsValue::from_str(&format!("V Hub WASM panic: {info}")));
    }));

    let doc = dom::document();

    // Inject unified Rust-owned stylesheet once.
    if doc.get_element_by_id("vhubStyles").is_none() {
        if let Ok(style_el) = doc.create_element("style") {
            style_el.set_id("vhubStyles");
            style_el.set_text_content(Some(styles::APP_STYLES));
            if let Some(head) = doc.head() {
                let _ = head.append_child(&style_el);
            }
        }
    }

    // Mount full application markup from Rust template into #app.
    if let Some(root) = doc.get_element_by_id("app") {
        root.set_inner_html(template::APP_TEMPLATE);
    }

    // Boot Rust application controller.
    let _app = app::App::boot();
    let _ = js_sys::Reflect::set(
        &dom::window(),
        &JsValue::from_str("VHUB_WASM_READY"),
        &JsValue::TRUE,
    );
}

#[cfg(test)]
mod tests {
    use crate::ai::local_smart_search;
    use crate::catalog::{
        format_episode_summary, get_filtered_movies, get_logical_episode_count,
        get_relative_episode, is_single_film, normalize_movies_from_value, validate_movie_batch,
    };
    use crate::models::{Episode, FilterState, Movie, RelativeEpisode, Season};
    use crate::text::{
        escape_css_url, get_season_presentation, is_valid_url, normalize_source_url,
        normalize_text, parse_episodes_text, sanitize_media_url, slugify,
    };
    use serde_json::json;
    use std::collections::HashMap;

    fn make_movie(id: &str, title: &str, seasons: Vec<(&str, usize)>) -> Movie {
        Movie {
            id: id.to_string(),
            title: title.to_string(),
            original_title: String::new(),
            thumbnail: "https://example.com/poster.jpg".to_string(),
            banner: "https://example.com/poster.jpg".to_string(),
            description: format!("Mô tả cho {title}"),
            category: vec!["Phim bộ".into(), "Hoạt hình".into()],
            categories: vec!["Phim bộ".into(), "Hoạt hình".into()],
            genres: vec!["Hành Động".into(), "Hoạt Hình".into()],
            country: "Nhật Bản".to_string(),
            year: Some(2024),
            status: "Hoàn thành".to_string(),
            is_new: true,
            views: 0.0,
            rating: 8.5,
            runtime_minutes: 24,
            updated_at: 0.0,
            source: "base".to_string(),
            seasons: seasons
                .into_iter()
                .enumerate()
                .map(|(si, (name, count))| Season {
                    name: name.to_string(),
                    episodes: (0..count)
                        .map(|ei| Episode {
                            id: format!("s{si}e{ei}"),
                            title: format!("Tập {}", ei + 1),
                            video_url: format!("https://embed1.streamc.xyz/embed.php?hash={si}{ei}"),
                            duration_seconds: 0,
                        })
                        .collect(),
                })
                .collect(),
        }
    }

    #[test]
    fn vietnamese_normalization_and_slugify() {
        assert_eq!(normalize_text("Đại Chiến Người Khổng Lồ"), "dai chien nguoi khong lo");
        assert_eq!(slugify("Đứa Con Của Thời Tiết"), "dua-con-cua-thoi-tiet");
    }

    #[test]
    fn single_film_dual_audio_counting_and_next() {
        let film = make_movie(
            "dua-con",
            "Đứa Con Của Thời Tiết",
            vec![("Lồng Tiếng", 1), ("Vietsub", 1)],
        );
        assert!(is_single_film(&film));
        assert_eq!(get_logical_episode_count(&film), 1);
        assert_eq!(format_episode_summary(&film), "Phim lẻ · 2 bản");
        // End of Lồng Tiếng must NOT jump into Vietsub!
        assert_eq!(get_relative_episode(&film, 0, 0, 1), None);
    }

    #[test]
    fn baki_language_aware_next_skips_other_language_of_same_part() {
        let baki = make_movie(
            "baki",
            "Baki",
            vec![
                ("Baki Phần 1 (2018) • Lồng Tiếng", 26),
                ("Baki Phần 1 (2018) • Vietsub", 25),
                ("Baki Phần 2 (2020) • Lồng Tiếng", 13),
                ("Baki Phần 2 (2020) • Vietsub", 13),
            ],
        );
        assert!(!is_single_film(&baki));
        assert_eq!(get_logical_episode_count(&baki), 39);
        assert_eq!(
            get_relative_episode(&baki, 0, 25, 1),
            Some(RelativeEpisode {
                season_index: 2,
                episode_index: 0
            })
        );
        assert_eq!(
            get_relative_episode(&baki, 1, 24, 1),
            Some(RelativeEpisode {
                season_index: 3,
                episode_index: 0
            })
        );
    }

    #[test]
    fn one_piece_end_of_dub_does_not_restart_sub() {
        let op = make_movie(
            "one-piece",
            "One Piece",
            vec![("Lồng Tiếng", 516), ("Vietsub", 1180)],
        );
        assert_eq!(get_logical_episode_count(&op), 1180);
        assert_eq!(get_relative_episode(&op, 0, 515, 1), None);
        assert_eq!(
            get_relative_episode(&op, 0, 514, 1),
            Some(RelativeEpisode {
                season_index: 0,
                episode_index: 515
            })
        );
    }

    #[test]
    fn offline_search_rejects_garbage_and_finds_season_names() {
        let movies = vec![
            make_movie(
                "dragon-ball",
                "Dragon Ball",
                vec![("Dragon Ball Super: Broly (2018) • Vietsub", 1)],
            ),
            make_movie(
                "thanh-guom-diet-quy",
                "Thanh Gươm Diệt Quỷ",
                vec![("Movie: Vô Hạn Thành (2025) • Lồng Tiếng", 1)],
            ),
        ];
        let ratings = HashMap::new();
        let (garbage_ids, _) = local_smart_search("xyzkhongtontai999", &movies, &ratings, &[], &[]);
        assert!(garbage_ids.is_empty());

        let (broly_ids, _) = local_smart_search("Broly", &movies, &ratings, &[], &[]);
        assert_eq!(broly_ids, vec!["dragon-ball".to_string()]);

        let (vht_ids, _) = local_smart_search("vo han thanh", &movies, &ratings, &[], &[]);
        assert_eq!(vht_ids, vec!["thanh-guom-diet-quy".to_string()]);
    }

    #[test]
    fn filters_work_for_single_films_and_country() {
        let mut vn = make_movie("mai", "Mai", vec![("Vietsub", 1)]);
        vn.country = "Việt Nam".to_string();
        let jp_dual = make_movie("totoro", "Totoro", vec![("Lồng Tiếng", 1), ("Vietsub", 1)]);
        let series = make_movie("baki", "Baki", vec![("Phần 1 • Vietsub", 26)]);
        let movies = vec![vn, jp_dual, series];

        let mut filters = FilterState::default();
        filters.episode_mode = "single".to_string();
        let singles = get_filtered_movies(
            &movies,
            "all",
            &filters,
            None,
            &HashMap::new(),
            &[],
            &[],
            &HashMap::new(),
        );
        assert_eq!(singles.len(), 2);

        filters.episode_mode = "all".to_string();
        filters.country = "Việt Nam".to_string();
        let vn_only = get_filtered_movies(
            &movies,
            "all",
            &filters,
            None,
            &HashMap::new(),
            &[],
            &[],
            &HashMap::new(),
        );
        assert_eq!(vn_only.len(), 1);
        assert_eq!(vn_only[0].id, "mai");
    }

    #[test]
    fn url_sanitization_and_validation() {
        assert!(!is_valid_url("javascript:alert(1)"));
        assert!(is_valid_url("https://img.nguonc.com/a.jpg"));
        assert_eq!(sanitize_media_url("javascript:alert(1)", "fallback.svg"), "fallback.svg");
        assert_eq!(sanitize_media_url("logo.svg", "fallback.svg"), "logo.svg");
        assert_eq!(
            normalize_source_url("https://youtu.be/dQw4w9WgXcQ", 42),
            "https://www.youtube.com/embed/dQw4w9WgXcQ?autoplay=1&rel=0&start=42"
        );
        assert!(escape_css_url("a'b)c").contains("\\'"));
        assert!(escape_css_url("a'b)c").contains("\\)"));
        let eps = parse_episodes_text("Tập 1: https://example.com/1\nTập 2 - https://example.com/2");
        assert_eq!(eps.len(), 2);
        assert_eq!(eps[0].title, "Tập 1");

        let bad_banner = json!([{
            "title": "Test",
            "thumbnail": "https://example.com/p.jpg",
            "banner": "javascript:alert(1)",
            "description": "Desc",
            "episodes": [{"title": "1", "videoUrl": "https://example.com/v"}]
        }]);
        assert!(validate_movie_batch(bad_banner.as_array().unwrap(), &[]).is_err());

        let normalized = normalize_movies_from_value(&bad_banner, "imported");
        assert_eq!(normalized[0].banner, "https://example.com/p.jpg");
    }

    #[test]
    fn season_presentation_handles_standalone_language() {
        let info = get_season_presentation("Lồng Tiếng");
        assert_eq!(info.base_title, "");
        assert_eq!(info.language, "Lồng Tiếng");
        assert_eq!(info.title, "Bản Lồng Tiếng");
    }

    #[test]
    fn real_catalog_integrity_and_search() {
        use std::collections::HashSet;
        let movies = crate::movies_data::load_base_movies();
        assert_eq!(movies.len(), 62);

        let mut seen_ids = HashSet::new();
        let mut total_eps = 0usize;
        for m in &movies {
            assert!(seen_ids.insert(m.id.as_str()), "Duplicate id: {}", m.id);
            assert!(is_valid_url(&m.thumbnail), "Invalid poster for {}", m.id);
            assert!(!m.seasons.is_empty(), "No seasons for {}", m.id);
            for s in &m.seasons {
                assert!(!s.episodes.is_empty(), "Empty season in {}", m.id);
                for ep in &s.episodes {
                    assert!(is_valid_url(&ep.video_url), "Invalid episode URL in {}: {}", m.id, ep.video_url);
                    total_eps += 1;
                }
            }
        }
        assert_eq!(total_eps, 6553);

        let vn = movies.iter().filter(|m| m.country == "Việt Nam").count();
        let jp = movies.iter().filter(|m| m.country == "Nhật Bản").count();
        let us = movies.iter().filter(|m| m.country == "Mỹ").count();
        assert_eq!((vn, jp, us), (9, 46, 7));

        let anim = movies.iter().filter(|m| m.category.iter().any(|c| c == "Hoạt hình")).count();
        assert_eq!(anim, 52);

        let singles = movies.iter().filter(|m| is_single_film(m)).count();
        assert_eq!(singles, 38);

        let ratings = HashMap::new();
        let (none, _) = local_smart_search("xyzkhongtontai999", &movies, &ratings, &[], &[]);
        assert!(none.is_empty());

        let (broly, _) = local_smart_search("Broly", &movies, &ratings, &[], &[]);
        assert_eq!(broly, vec!["dragon-ball".to_string()]);

        let (vht, _) = local_smart_search("vo han thanh", &movies, &ratings, &[], &[]);
        assert_eq!(vht.first().map(String::as_str), Some("thanh-guom-diet-quy"));

        let (totoro, _) = local_smart_search("totoro", &movies, &ratings, &[], &[]);
        assert_eq!(totoro, vec!["hang-xom-cua-toi-la-totoro".to_string()]);
    }
}
