use crate::ai::recommend_movies;
use crate::catalog::{
    episode_key, format_episode_summary, get_category_movies, get_continue_movies,
    get_episode_progress, get_episode_source, get_episode_status, get_filtered_movies,
    get_movie_category_text, get_relative_episode, get_saved_episode_position,
    get_trending_movies, infer_categories, is_single_film, merge_movies, normalize_movies_from_value,
    shared_genre_count, trending_score, validate_movie_batch,
};
use crate::dom::{
    by_id, create_hls_instance, current_year, details_el, document,
    escape_selector_attr, exit_fullscreen, focus_el, focus_id, form_el, hls_call_0, hls_call_1,
    hls_is_supported, html_el, iframe_el, img_el, input_el, is_hidden, is_visible,
    load_movie_data_json, lock_landscape_orientation, now_ms, request_fullscreen,
    scroll_into_view, scroll_window_top, select_el, set_attr, set_disabled, set_hidden, set_html,
    set_text, textarea_el, try_native_share, unlock_screen_orientation,
    unregister_legacy_service_workers, video_el, window, write_clipboard,
};
use crate::groq;
use crate::models::{
    Comment, EpisodePosition, FilterState, HistoryEntry, Movie, MovieProgress, Settings,
    SmartSearchResult, EPISODE_PAGE_SIZE, NAV_ITEMS,
};
use crate::remote::{
    is_tv_device, is_typing_target, move_focus, normalize_remote_key, KeyGuard,
};
use crate::render::{
    build_structured_data_json, render_comments_html, render_continue_card_html,
    render_detail_episodes_html, render_detail_meta_html, render_episode_page_options,
    render_hero_html, render_history_html, render_movie_card_html, render_navigation_html,
    render_player_episodes_html, render_quick_prompts_html, render_rating_html,
    render_season_options_html, render_season_tabs_html,
};
use crate::storage::{
    load_json, load_json_with_legacy, save_json, KEY_COMMENTS, KEY_FAVORITES, KEY_HISTORY,
    KEY_IMPORTED, KEY_PROGRESS, KEY_RATINGS, KEY_SETTINGS, LEGACY_FAVORITES, LEGACY_PROGRESS,
    LEGACY_SETTINGS,
};
use crate::text::{
    create_poster_placeholder, escape_attr, escape_css_url, escape_html, format_playback_clock,
    get_season_presentation, is_embed_url, is_hls_url, is_valid_url, normalize_source_url,
    normalize_text, parse_episode_number, parse_episodes_text, readable_episode_title, repair_text,
    slugify, split_list,
};
use js_sys::{Function, Math, Reflect};
use serde_json::{json, Value};
use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::rc::Rc;
use wasm_bindgen::closure::Closure;
use wasm_bindgen::prelude::*;
use wasm_bindgen::JsCast;
use wasm_bindgen_futures::{spawn_local, JsFuture};
use web_sys::{
    Element, Event, FormData, HtmlElement, HtmlImageElement, HtmlScriptElement, KeyboardEvent,
    ScrollLogicalPosition, Url, UrlSearchParams,
};

struct AppState {
    detail_page: usize,
    player_page: usize,
    player_browse_season_index: usize,
    player_list_open: bool,
    base_movies: Vec<Movie>,
    imported_raw: Vec<Value>,
    movies: Vec<Movie>,
    active_category: String,
    active_movie_id: Option<String>,
    active_season_index: usize,
    active_episode_index: usize,
    active_smart_result: Option<SmartSearchResult>,
    smart_search_busy: bool,
    hls: Option<JsValue>,
    progress_timer: Option<i32>,
    player_controls_timer: Option<i32>,
    auto_next_timer: Option<i32>,
    auto_next_interval: Option<i32>,
    auto_next_origin: Option<String>,
    toast_timer: Option<i32>,
    search_debounce_timer: Option<i32>,
    last_progress_persist_at: f64,
    last_focused: Option<Element>,
    progress: HashMap<String, MovieProgress>,
    favorites: Vec<String>,
    history: Vec<HistoryEntry>,
    settings: Settings,
    ratings: HashMap<String, u8>,
    comments: HashMap<String, Vec<Comment>>,
    key_guard: KeyGuard,
}

#[derive(Clone)]
pub struct App(Rc<RefCell<AppState>>);

impl App {
    pub fn boot() -> Self {
        let raw_base = load_movie_data_json();
        let base_movies = normalize_movies_from_value(&raw_base, "base");
        let imported_raw: Vec<Value> = load_json(KEY_IMPORTED).unwrap_or_default();
        let imported_movies =
            normalize_movies_from_value(&Value::Array(imported_raw.clone()), "imported");
        let movies = merge_movies(&base_movies, &imported_movies);

        let state = AppState {
            detail_page: 0,
            player_page: 0,
            player_browse_season_index: 0,
            player_list_open: false,
            base_movies,
            imported_raw,
            movies,
            active_category: "all".to_string(),
            active_movie_id: None,
            active_season_index: 0,
            active_episode_index: 0,
            active_smart_result: None,
            smart_search_busy: false,
            hls: None,
            progress_timer: None,
            player_controls_timer: None,
            auto_next_timer: None,
            auto_next_interval: None,
            auto_next_origin: None,
            toast_timer: None,
            search_debounce_timer: None,
            last_progress_persist_at: 0.0,
            last_focused: None,
            progress: load_json_with_legacy(KEY_PROGRESS, LEGACY_PROGRESS),
            favorites: load_json_with_legacy(KEY_FAVORITES, LEGACY_FAVORITES),
            history: load_json(KEY_HISTORY).unwrap_or_default(),
            settings: load_json_with_legacy(KEY_SETTINGS, LEGACY_SETTINGS),
            ratings: load_json(KEY_RATINGS).unwrap_or_default(),
            comments: load_json(KEY_COMMENTS).unwrap_or_default(),
            key_guard: KeyGuard::default(),
        };

        let app = Self(Rc::new(RefCell::new(state)));
        app.apply_theme();
        app.apply_remote_navigation_mode();
        app.bind_events();
        app.render_filter_options();
        set_html("quickPrompts", &render_quick_prompts_html());
        app.render_all();
        app.apply_route_from_url(false);
        unregister_legacy_service_workers();

        if app.is_remote_navigation_enabled() {
            focus_id("homeButton");
        }
        app
    }

    fn rebuild_movie_list(&self) {
        let mut st = self.0.borrow_mut();
        let imported =
            normalize_movies_from_value(&Value::Array(st.imported_raw.clone()), "imported");
        st.movies = merge_movies(&st.base_movies, &imported);
    }

    fn read_filters(&self) -> FilterState {
        FilterState {
            query: input_el("searchInput").map(|i| i.value()).unwrap_or_default(),
            genre: select_el("genreFilter")
                .map(|s| s.value())
                .filter(|v| !v.is_empty())
                .unwrap_or_else(|| "all".into()),
            year: select_el("yearFilter")
                .map(|s| s.value())
                .filter(|v| !v.is_empty())
                .unwrap_or_else(|| "all".into()),
            country: select_el("countryFilter")
                .map(|s| s.value())
                .filter(|v| !v.is_empty())
                .unwrap_or_else(|| "all".into()),
            status: select_el("statusFilter")
                .map(|s| s.value())
                .filter(|v| !v.is_empty())
                .unwrap_or_else(|| "all".into()),
            episode_mode: select_el("episodeFilter")
                .map(|s| s.value())
                .filter(|v| !v.is_empty())
                .unwrap_or_else(|| "all".into()),
            sort: select_el("sortFilter")
                .map(|s| s.value())
                .filter(|v| !v.is_empty())
                .unwrap_or_else(|| "smart".into()),
        }
    }

    fn bind_events(&self) {
        // Home button
        self.on("homeButton", "click", |app, _| {
            {
                let mut st = app.0.borrow_mut();
                st.active_category = "all".to_string();
                st.active_smart_result = None;
            }
            if let Some(inp) = input_el("searchInput") {
                inp.set_value("");
            }
            app.render_all();
            app.replace_route();
            let target = by_id("movieGrid")
                .and_then(|g| g.query_selector("[data-focusable]").ok().flatten())
                .or_else(|| by_id("searchInput"));
            focus_el(target.as_ref());
        });

        // Nav category buttons
        self.on("navList", "click", |app, evt| {
            let Some(btn) = closest_from_event(&evt, "[data-category-id]") else { return };
            let Some(cat) = btn.get_attribute("data-category-id") else { return };
            {
                let mut st = app.0.borrow_mut();
                st.active_category = cat.clone();
                st.active_smart_result = None;
            }
            app.render_all();
            app.replace_route();
            if let Some(nav) = by_id("navList") {
                let sel = format!("[data-category-id=\"{}\"]", escape_selector_attr(&cat));
                let target = nav.query_selector(&sel).ok().flatten();
                focus_el(target.as_ref());
            }
        });

        // Header utilities menu
        self.on("headerMenu", "click", |_app, evt| {
            if closest_from_event(&evt, ".header-menu-panel button").is_some() {
                if let Some(menu) = details_el("headerMenu") {
                    menu.set_open(false);
                }
            }
        });
        self.on_doc("click", false, |_app, evt| {
            if let Some(menu) = details_el("headerMenu") {
                if menu.open() {
                    let target_node = evt.target().and_then(|t| t.dyn_into::<web_sys::Node>().ok());
                    if !menu.contains(target_node.as_ref()) {
                        menu.set_open(false);
                    }
                }
            }
        });

        // Mobile bottom tabbar
        self.on("mobileTabbar", "click", |app, evt| {
            let Some(btn) = closest_from_event(&evt, "button") else { return };
            let cat = match btn.id().as_str() {
                "mobileHomeButton" => Some("all"),
                "mobileSeriesButton" => Some("series"),
                "mobileContinueButton" => Some("continue"),
                "mobileFavoritesButton" => Some("favorites"),
                _ => None,
            };
            if let Some(c) = cat {
                app.navigate_category(c);
            }
        });

        // App shell shelf "see all" & horizontal scroll arrows
        self.on("appShell", "click", |app, evt| {
            if let Some(btn) = closest_from_event(&evt, "[data-show-category]") {
                if let Some(cat) = btn.get_attribute("data-show-category") {
                    app.navigate_category(&cat);
                }
            }
            if let Some(arrow) = closest_from_event(&evt, "[data-row-scroll]") {
                if let Some(row_id) = arrow.get_attribute("data-row-scroll") {
                    if let Some(row) = by_id(&row_id) {
                        let dir = if arrow.get_attribute("data-scroll-direction").as_deref()
                            == Some("prev")
                        {
                            -1.0
                        } else {
                            1.0
                        };
                        let dist = ((row.client_width() as f64) * 0.82).max(210.0) * dir;
                        let opts = web_sys::ScrollToOptions::new();
                        opts.set_left(dist);
                        opts.set_behavior(web_sys::ScrollBehavior::Smooth);
                        row.scroll_by_with_scroll_to_options(&opts);
                    }
                }
            }
        });

        // Movie cards
        for id in [
            "seriesRow",
            "animationRow",
            "movieRow",
            "movieGrid",
            "recommendedRow",
            "relatedRow",
            "continueRow",
        ] {
            self.on(id, "click", |app, evt| {
                if let Some(card) = closest_from_event(&evt, "[data-movie-id]") {
                    if let Some(movie_id) = card.get_attribute("data-movie-id") {
                        app.open_detail(&movie_id, None, None, false, false, false);
                    }
                }
            });
        }

        // Hero buttons
        self.on("heroSection", "click", |app, evt| {
            if let Some(play_btn) = closest_from_event(&evt, "[data-hero-play]") {
                if let Some(id) = play_btn.get_attribute("data-hero-play") {
                    app.open_detail(&id, None, None, true, false, false);
                }
            } else if let Some(detail_btn) = closest_from_event(&evt, "[data-hero-detail]") {
                if let Some(id) = detail_btn.get_attribute("data-hero-detail") {
                    app.open_detail(&id, None, None, false, false, false);
                }
            }
        });

        // Rail utility buttons
        self.on("randomButton", "click", |app, _| app.play_random_movie());
        self.on("assistantButton", "click", |app, _| app.open_assistant());
        self.on("adminButton", "click", |app, _| app.open_admin());
        self.on("historyButton", "click", |app, _| app.open_history_panel());
        self.on("themeButton", "click", |app, _| app.toggle_theme());
        self.on("remoteModeButton", "click", |app, _| {
            let enabled = {
                let mut st = app.0.borrow_mut();
                st.settings.remote_navigation = !st.settings.remote_navigation;
                save_json(KEY_SETTINGS, &st.settings);
                st.settings.remote_navigation
            };
            app.apply_remote_navigation_mode();
            app.show_toast(if enabled {
                "Đã bật chọn bằng phím mũi tên."
            } else {
                "Đã tắt chọn bằng phím mũi tên."
            });
        });

        // Search input (180ms debounce) & smart search form
        self.on("searchInput", "input", |app, _| {
            let prev = app.0.borrow_mut().search_debounce_timer.take();
            if let Some(id) = prev {
                window().clear_timeout_with_handle(id);
            }
            let app_clone = app.clone();
            let cb = Closure::once(move || {
                app_clone.0.borrow_mut().search_debounce_timer = None;
                app_clone.0.borrow_mut().active_smart_result = None;
                app_clone.render_home();
            });
            if let Ok(id) = window().set_timeout_with_callback_and_timeout_and_arguments_0(
                cb.as_ref().unchecked_ref::<Function>(),
                180,
            ) {
                app.0.borrow_mut().search_debounce_timer = Some(id);
            }
            cb.forget();
        });
        self.on("searchForm", "submit", |app, evt| {
            evt.prevent_default();
            app.run_smart_search();
        });

        // Filter selects
        for id in [
            "genreFilter",
            "yearFilter",
            "countryFilter",
            "statusFilter",
            "episodeFilter",
            "sortFilter",
        ] {
            self.on(id, "change", |app, _| app.render_home());
        }

        // Detail actions
        self.on("clearHistoryButton", "click", |app, _| app.clear_all_history());
        self.on("closeDetailButton", "click", |app, _| app.close_detail(false));
        self.on("detailBackdrop", "click", |app, _| app.close_detail(false));
        self.on("playButton", "click", |app, _| app.play_current_selection(false));
        self.on("favoriteButton", "click", |app, _| app.toggle_favorite());
        self.on("shareButton", "click", |app, _| app.share_current_movie());
        self.on("clearMovieProgressButton", "click", |app, _| {
            app.clear_movie_progress()
        });

        self.on("ratingBox", "click", |app, evt| {
            if let Some(btn) = closest_from_event(&evt, "[data-rating]") {
                if let Some(val) = btn
                    .get_attribute("data-rating")
                    .and_then(|s| s.parse::<u8>().ok())
                {
                    app.rate_current_movie(val);
                }
            }
        });

        self.on("seasonTabs", "click", |app, evt| {
            if let Some(btn) = closest_from_event(&evt, "[data-season-index]") {
                if let Some(idx) = btn
                    .get_attribute("data-season-index")
                    .and_then(|s| s.parse::<usize>().ok())
                {
                    app.select_detail_season(idx);
                }
            }
        });
        self.on("seasonQuickSelect", "change", |app, _| {
            if let Some(sel) = select_el("seasonQuickSelect") {
                if let Ok(idx) = sel.value().parse::<usize>() {
                    app.select_detail_season(idx);
                }
            }
        });

        self.on("detailPagePrev", "click", |app, _| {
            {
                let mut st = app.0.borrow_mut();
                st.detail_page = st.detail_page.saturating_sub(1);
            }
            app.render_detail_episodes();
            focus_id("detailPagePrev");
        });
        self.on("detailPageNext", "click", |app, _| {
            app.0.borrow_mut().detail_page += 1;
            app.render_detail_episodes();
            focus_id("detailPageNext");
        });
        self.on("detailPageSelect", "change", |app, _| {
            let page = select_el("detailPageSelect")
                .and_then(|s| s.value().parse::<usize>().ok())
                .unwrap_or(0);
            app.0.borrow_mut().detail_page = page;
            app.render_detail_episodes();
            let target = by_id("episodeGrid")
                .and_then(|g| g.query_selector("[data-focusable]").ok().flatten());
            focus_el(target.as_ref());
        });

        self.on("episodeJumpForm", "submit", |app, evt| {
            evt.prevent_default();
            app.jump_to_episode();
        });

        self.on("episodeGrid", "click", |app, evt| {
            let Some(btn) = closest_from_event(&evt, "[data-season-index][data-episode-index]")
            else {
                return;
            };
            let s_idx = btn
                .get_attribute("data-season-index")
                .and_then(|s| s.parse::<usize>().ok())
                .unwrap_or(0);
            let e_idx = btn
                .get_attribute("data-episode-index")
                .and_then(|s| s.parse::<usize>().ok())
                .unwrap_or(0);
            {
                let mut st = app.0.borrow_mut();
                st.active_season_index = s_idx;
                st.active_episode_index = e_idx;
                st.detail_page = e_idx / EPISODE_PAGE_SIZE;
            }
            app.render_detail_episodes();
            app.play_current_selection(false);
        });

        self.on("commentForm", "submit", |app, evt| {
            evt.prevent_default();
            app.add_current_comment();
        });

        // Video player events
        self.on("videoPlayer", "timeupdate", |app, _| {
            app.save_current_playback_time(false);
        });
        self.on("videoPlayer", "seeked", |app, _| {
            app.save_current_playback_time(true);
        });
        self.on("videoPlayer", "durationchange", |app, _| {
            app.update_live_progress_ui();
        });
        self.on("videoPlayer", "play", |app, _| {
            app.show_player_controls(false);
        });
        self.on("videoPlayer", "pause", |app, _| {
            app.save_current_playback_time(true);
            app.show_player_controls(true);
        });
        self.on("videoPlayer", "loadedmetadata", |app, _| {
            app.restore_playback_time();
            app.update_live_progress_ui();
        });
        self.on("videoPlayer", "ended", |app, _| {
            app.show_player_controls(true);
            app.handle_episode_ended("video-ended");
        });
        self.on("videoPlayer", "error", |app, _| {
            if is_hidden("playerView") || is_hidden("videoPlayer") {
                return;
            }
            let has_src = by_id("videoPlayer")
                .and_then(|v| v.get_attribute("src"))
                .map(|s| !s.is_empty())
                .unwrap_or(false);
            if !has_src {
                return;
            }
            app.show_player_controls(true);
            app.show_toast("Không phát được nguồn video này. Hãy thử tập hoặc bản phát khác.");
        });

        // Player view pointer & control buttons
        self.on("playerView", "pointermove", |app, _| {
            app.show_player_controls(false)
        });
        self.on("playerView", "touchstart", |app, _| {
            app.show_player_controls(false)
        });
        self.on("playerView", "click", |app, evt| {
            app.show_player_controls(false);
            if closest_from_event(&evt, "button, input, select, textarea, a").is_some()
                || closest_from_event(&evt, ".watch-sidebar").is_some()
            {
                return;
            }
            let target_id = if is_hidden("videoPlayer") {
                "iframePlayer"
            } else {
                "videoPlayer"
            };
            focus_id(target_id);
        });
        self.on("playerEmbedButton", "click", |_app, evt| {
            evt.stop_propagation();
            focus_id("iframePlayer");
        });
        self.on("playerMarkDoneButton", "click", |app, evt| {
            evt.stop_propagation();
            if is_hidden("playerView") || !is_hidden("videoPlayer") {
                return;
            }
            app.handle_episode_ended("iframe-confirmed");
        });
        self.on("autoNextPlayButton", "click", |app, _| {
            let active = app.0.borrow().auto_next_origin.is_some();
            if !active {
                return;
            }
            app.cancel_auto_next();
            app.play_next_episode();
        });
        self.on("autoNextCancelButton", "click", |app, _| {
            app.cancel_auto_next();
            app.show_toast("Đã hủy tự chuyển tập.");
        });
        self.on("playerCloseButton", "click", |app, evt| {
            evt.stop_propagation();
            app.close_player(false);
        });
        self.on("playerFullscreenButton", "click", |app, evt| {
            evt.stop_propagation();
            app.enter_landscape_playback(true);
        });
        self.on("playerPrevButton", "click", |app, evt| {
            evt.stop_propagation();
            app.play_previous_episode();
        });
        self.on("playerNextButton", "click", |app, evt| {
            evt.stop_propagation();
            app.play_next_episode();
        });
        self.on("playerDetailButton", "click", |app, evt| {
            evt.stop_propagation();
            app.close_player(false);
        });
        self.on("playerFavoriteButton", "click", |app, evt| {
            evt.stop_propagation();
            app.toggle_favorite();
        });
        self.on("playerShareButton", "click", |app, evt| {
            evt.stop_propagation();
            app.share_current_movie();
        });
        self.on("playerEpisodeToggle", "click", |app, evt| {
            evt.stop_propagation();
            {
                let mut st = app.0.borrow_mut();
                st.player_list_open = !st.player_list_open;
            }
            app.update_player_list_toggle();
        });
        self.on("playerSeasonSelect", "change", |app, _| {
            let idx = select_el("playerSeasonSelect")
                .and_then(|s| s.value().parse::<usize>().ok())
                .unwrap_or(0);
            {
                let mut st = app.0.borrow_mut();
                st.player_browse_season_index = idx;
                st.player_page = 0;
            }
            app.render_player_view();
            focus_id("playerSeasonSelect");
        });
        self.on("playerPagePrev", "click", |app, _| {
            {
                let mut st = app.0.borrow_mut();
                st.player_page = st.player_page.saturating_sub(1);
            }
            app.render_player_view();
            focus_id("playerPagePrev");
        });
        self.on("playerPageNext", "click", |app, _| {
            app.0.borrow_mut().player_page += 1;
            app.render_player_view();
            focus_id("playerPageNext");
        });
        self.on("playerPageSelect", "change", |app, _| {
            let page = select_el("playerPageSelect")
                .and_then(|s| s.value().parse::<usize>().ok())
                .unwrap_or(0);
            app.0.borrow_mut().player_page = page;
            app.render_player_view();
            let target = by_id("playerEpisodeList")
                .and_then(|g| g.query_selector("[data-focusable]").ok().flatten());
            focus_el(target.as_ref());
        });
        self.on("playerEpisodeList", "click", |app, evt| {
            let Some(btn) = closest_from_event(&evt, "[data-player-season][data-player-episode]")
            else {
                return;
            };
            let s_idx = btn
                .get_attribute("data-player-season")
                .and_then(|s| s.parse::<usize>().ok())
                .unwrap_or(0);
            let e_idx = btn
                .get_attribute("data-player-episode")
                .and_then(|s| s.parse::<usize>().ok())
                .unwrap_or(0);
            {
                let mut st = app.0.borrow_mut();
                st.active_season_index = s_idx;
                st.active_episode_index = e_idx;
                st.detail_page = e_idx / EPISODE_PAGE_SIZE;
            }
            app.render_detail_episodes();
            app.play_current_selection(false);
        });

        // AI Assistant panel
        self.on("closeAssistantButton", "click", |app, _| app.close_assistant());
        if let Some(inp) = input_el("groqKeyInput") {
            inp.set_value(&groq::get_api_key());
        }
        self.on("groqKeyInput", "change", |app, _| {
            if let Some(inp) = input_el("groqKeyInput") {
                groq::set_api_key(&inp.value());
                app.show_toast(if groq::is_configured() {
                    "Đã lưu Groq API key trên trình duyệt."
                } else {
                    "Đã tắt Groq, dùng AI offline."
                });
            }
        });
        self.on("quickPrompts", "click", |app, evt| {
            if let Some(btn) = closest_from_event(&evt, "[data-prompt]") {
                if let Some(prompt) = btn.get_attribute("data-prompt") {
                    if let Some(ta) = textarea_el("chatInput") {
                        ta.set_value(&prompt);
                    }
                    app.submit_chat_prompt();
                }
            }
        });
        self.on("chatForm", "submit", |app, evt| {
            evt.prevent_default();
            app.submit_chat_prompt();
        });
        self.on("chatInput", "keydown", |app, evt| {
            if let Ok(ke) = evt.clone().dyn_into::<KeyboardEvent>() {
                if ke.key() == "Enter" && !ke.shift_key() {
                    evt.prevent_default();
                    app.submit_chat_prompt();
                }
            }
        });

        // Admin panel
        self.on("closeAdminButton", "click", |app, _| app.close_admin());
        self.on("movieForm", "submit", |app, evt| {
            evt.prevent_default();
            app.add_movie_from_form();
        });
        self.on("exportMoviesButton", "click", |app, _| {
            app.export_imported_movies()
        });
        self.on("clearImportedButton", "click", |app, _| {
            app.clear_imported_movies()
        });
        self.on("importJsonButton", "click", |app, _| {
            app.import_json_movies()
        });

        // History panel
        self.on("closeHistoryButton", "click", |app, _| {
            app.close_history_panel()
        });
        self.on("historyList", "click", |app, evt| {
            if closest_from_event(&evt, "[data-clear-history]").is_some() {
                app.clear_all_history();
            } else if let Some(btn) = closest_from_event(&evt, "[data-open-history]") {
                if let Some(id) = btn.get_attribute("data-open-history") {
                    app.close_history_panel();
                    app.open_detail(&id, None, None, false, false, false);
                }
            } else if let Some(btn) = closest_from_event(&evt, "[data-remove-history]") {
                if let Some(id) = btn.get_attribute("data-remove-history") {
                    app.remove_movie_history(&id);
                }
            }
        });

        // Finished modal
        self.on("replayButton", "click", |app, _| {
            set_hidden("finishedModal", true);
            {
                let mut st = app.0.borrow_mut();
                st.active_season_index = 0;
                st.active_episode_index = 0;
            }
            app.play_current_selection(false);
        });
        self.on("showRecommendationsButton", "click", |app, _| {
            set_hidden("finishedModal", true);
            app.close_player(false);
            app.close_detail(false);
            app.0.borrow_mut().active_category = "trending".to_string();
            app.render_all();
            let target = by_id("recommendedRow")
                .and_then(|r| r.query_selector("[data-focusable]").ok().flatten())
                .or_else(|| {
                    by_id("movieGrid")
                        .and_then(|g| g.query_selector("[data-focusable]").ok().flatten())
                });
            focus_el(target.as_ref());
        });
        self.on("closeFinishedButton", "click", |app, _| {
            set_hidden("finishedModal", true);
            app.close_player(false);
        });

        // Global keyboard, visibility, image error fallback, popstate
        self.on_doc("keydown", false, |app, evt| app.handle_global_keys(evt));
        self.on_doc("keyup", false, |app, evt| app.handle_global_keys(evt));
        self.on_doc("visibilitychange", false, |app, _| {
            if document().hidden() && !is_hidden("playerView") {
                app.save_current_playback_time(true);
            }
        });
        self.on_win("pagehide", |app, _| {
            if !is_hidden("playerView") {
                app.save_current_playback_time(true);
            }
        });
        self.on_doc("error", true, |_app, evt| {
            let Some(target) = evt.target() else { return };
            let Ok(img) = target.dyn_into::<HtmlImageElement>() else { return };
            if img.dataset().get("fallbackApplied").is_some() {
                return;
            }
            let _ = img.dataset().set("fallbackApplied", "true");
            let alt = img.alt();
            let title = if alt.trim().is_empty() { "V Hub" } else { &alt };
            let is_wide = img.class_list().contains("continue-thumb");
            img.set_src(&create_poster_placeholder(title, is_wide));
        });
        self.on_win("popstate", |app, _| {
            app.apply_route_from_url(false);
        });
    }

    fn on<F: Fn(App, Event) + 'static>(&self, id: &str, event: &str, handler: F) {
        let Some(el) = by_id(id) else { return };
        let app = self.clone();
        let cb = Closure::wrap(Box::new(move |evt: Event| {
            handler(app.clone(), evt);
        }) as Box<dyn FnMut(Event)>);
        let _ = el.add_event_listener_with_callback(event, cb.as_ref().unchecked_ref());
        cb.forget();
    }

    fn on_doc<F: Fn(App, Event) + 'static>(&self, event: &str, capture: bool, handler: F) {
        let app = self.clone();
        let cb = Closure::wrap(Box::new(move |evt: Event| {
            handler(app.clone(), evt);
        }) as Box<dyn FnMut(Event)>);
        let _ = document().add_event_listener_with_callback_and_bool(
            event,
            cb.as_ref().unchecked_ref(),
            capture,
        );
        cb.forget();
    }

    fn on_win<F: Fn(App, Event) + 'static>(&self, event: &str, handler: F) {
        let app = self.clone();
        let cb = Closure::wrap(Box::new(move |evt: Event| {
            handler(app.clone(), evt);
        }) as Box<dyn FnMut(Event)>);
        let _ = window().add_event_listener_with_callback(event, cb.as_ref().unchecked_ref());
        cb.forget();
    }

    fn render_all(&self) {
        self.render_navigation();
        self.render_home();
        self.render_mobile_tabs();
        let active = self.get_active_movie();
        self.update_seo(active.as_ref());
    }

    fn navigate_category(&self, category: &str) {
        {
            let mut st = self.0.borrow_mut();
            st.active_category = category.to_string();
            st.active_smart_result = None;
        }
        if let Some(inp) = input_el("searchInput") {
            inp.set_value("");
        }
        self.render_all();
        self.replace_route();
        scroll_window_top();
    }

    fn render_mobile_tabs(&self) {
        let active_cat = self.0.borrow().active_category.clone();
        let pairs = [
            ("mobileHomeButton", "all"),
            ("mobileSeriesButton", "series"),
            ("mobileContinueButton", "continue"),
            ("mobileFavoritesButton", "favorites"),
        ];
        for (id, cat) in pairs {
            if let Some(btn) = by_id(id) {
                let active = active_cat == cat;
                let _ = btn.class_list().toggle_with_force("active", active);
                if active {
                    let _ = btn.set_attribute("aria-current", "page");
                } else {
                    let _ = btn.remove_attribute("aria-current");
                }
            }
        }
    }

    fn render_navigation(&self) {
        let html = {
            let st = self.0.borrow();
            render_navigation_html(
                &st.movies,
                &st.active_category,
                &st.progress,
                &st.favorites,
                &st.ratings,
            )
        };
        set_html("navList", &html);
    }

    fn render_filter_options(&self) {
        let (genres, years, countries, statuses) = {
            let st = self.0.borrow();
            let mut g_set = HashSet::new();
            let mut y_set = HashSet::new();
            let mut c_set = HashSet::new();
            let mut s_set = HashSet::new();
            for m in &st.movies {
                for g in &m.genres {
                    let clean = g.trim();
                    if !clean.is_empty() {
                        g_set.insert(clean.to_string());
                    }
                }
                if let Some(y) = m.year {
                    y_set.insert(y);
                }
                if !m.country.trim().is_empty() {
                    c_set.insert(m.country.trim().to_string());
                }
                if !m.status.trim().is_empty() {
                    s_set.insert(m.status.trim().to_string());
                }
            }
            let mut genres: Vec<String> = g_set.into_iter().collect();
            genres.sort_by(|a, b| normalize_text(a).cmp(&normalize_text(b)));
            let mut years_num: Vec<u32> = y_set.into_iter().collect();
            years_num.sort_by(|a, b| b.cmp(a));
            let years: Vec<String> = years_num.into_iter().map(|y| y.to_string()).collect();
            let mut countries: Vec<String> = c_set.into_iter().collect();
            countries.sort_by(|a, b| normalize_text(a).cmp(&normalize_text(b)));
            let mut statuses: Vec<String> = s_set.into_iter().collect();
            statuses.sort_by(|a, b| normalize_text(a).cmp(&normalize_text(b)));
            (genres, years, countries, statuses)
        };

        fill_select("genreFilter", "Tất cả thể loại", &genres);
        fill_select("yearFilter", "Tất cả năm", &years);
        fill_select("countryFilter", "Tất cả quốc gia", &countries);
        fill_select("statusFilter", "Tất cả trạng thái", &statuses);
    }

    fn render_home(&self) {
        let filters = self.read_filters();
        let query = filters.query.trim().to_string();

        let (
            page_title,
            grid_eyebrow,
            grid_title,
            result_count,
            smart_busy,
            hero_movie,
            hero_prog,
            continue_html,
            continue_empty,
            rec_html,
            show_collections,
            series_html,
            series_empty,
            anim_html,
            anim_empty,
            movie_html,
            movie_empty,
            grid_html,
        ) = {
            let st = self.0.borrow();
            let nav_item = NAV_ITEMS
                .iter()
                .find(|item| item.id == st.active_category)
                .unwrap_or(&NAV_ITEMS[0]);

            let smart_ids = st
                .active_smart_result
                .as_ref()
                .filter(|r| r.query == query)
                .map(|r| r.movie_ids.as_slice());
            let smart_note = st
                .active_smart_result
                .as_ref()
                .filter(|r| r.query == query)
                .map(|r| r.note.clone());

            let filtered = get_filtered_movies(
                &st.movies,
                &st.active_category,
                &filters,
                smart_ids,
                &st.progress,
                &st.favorites,
                &st.history,
                &st.ratings,
            );

            let trending = get_trending_movies(&st.movies, &st.progress, &st.favorites, &st.ratings);
            let hero_m = filtered
                .first()
                .copied()
                .or_else(|| trending.first().copied())
                .or_else(|| st.movies.first())
                .cloned();
            let hero_p = hero_m.as_ref().and_then(|m| st.progress.get(&m.id).cloned());

            let cont_items: Vec<&Movie> = if st.active_category == "continue" {
                Vec::new()
            } else {
                get_continue_movies(&st.movies, &st.progress)
                    .into_iter()
                    .take(12)
                    .collect()
            };
            let continue_html: String = cont_items
                .iter()
                .map(|m| render_continue_card_html(m, st.progress.get(&m.id)))
                .collect();

            let recs = recommend_movies(
                &st.movies,
                &st.history,
                &st.favorites,
                &st.ratings,
                current_year(),
                12,
            );
            let rec_html: String = recs
                .iter()
                .map(|m| render_movie_card_html(m, "row", &st.progress, &st.favorites, &st.ratings))
                .collect();

            let show_cols = st.active_category == "all"
                && query.is_empty()
                && st.active_smart_result.is_none()
                && filters.genre == "all"
                && filters.year == "all"
                && filters.country == "all"
                && filters.status == "all"
                && filters.episode_mode == "all";

            let render_col = |cat: &str| -> (String, bool) {
                if !show_cols {
                    return (String::new(), true);
                }
                let list = get_category_movies(&st.movies, cat, &st.progress, &st.favorites, &st.ratings);
                let html: String = list
                    .iter()
                    .take(14)
                    .map(|m| {
                        render_movie_card_html(m, "row", &st.progress, &st.favorites, &st.ratings)
                    })
                    .collect();
                (html, list.is_empty())
            };

            let (series_html, series_empty) = render_col("series");
            let (anim_html, anim_empty) = render_col("animation");
            let (movie_html, movie_empty) = render_col("movie");

            let grid_html = if filtered.is_empty() {
                "<div class=\"empty-state\">Không tìm thấy phim phù hợp. Thử bỏ bớt bộ lọc hoặc hỏi AI Assistant bằng mô tả tự nhiên.</div>".to_string()
            } else {
                filtered
                    .iter()
                    .map(|m| {
                        render_movie_card_html(m, "grid", &st.progress, &st.favorites, &st.ratings)
                    })
                    .collect()
            };

            let page_title = if !query.is_empty() {
                format!("Kết quả cho \"{query}\"")
            } else {
                nav_item.label.to_string()
            };
            let grid_eyebrow = smart_note.unwrap_or_else(|| nav_item.eyebrow.to_string());
            let grid_title = if !query.is_empty() {
                "Tìm kiếm thông minh".to_string()
            } else {
                nav_item.label.to_string()
            };

            (
                page_title,
                grid_eyebrow,
                grid_title,
                format!("{} phim", filtered.len()),
                st.smart_search_busy,
                hero_m,
                hero_p,
                continue_html,
                cont_items.is_empty(),
                rec_html,
                show_cols,
                series_html,
                series_empty,
                anim_html,
                anim_empty,
                movie_html,
                movie_empty,
                grid_html,
            )
        };

        set_text("pageTitle", &page_title);
        set_text("gridEyebrow", &grid_eyebrow);
        set_text("gridTitle", &grid_title);
        set_text("resultCount", &result_count);
        set_disabled("smartSearchButton", smart_busy);
        set_text(
            "smartSearchButton",
            if smart_busy { "Đang tìm..." } else { "Tìm AI" },
        );

        if let Some(hero) = hero_movie {
            let hero_img = if !hero.banner.is_empty() {
                &hero.banner
            } else {
                &hero.thumbnail
            };
            if let Some(el) = html_el("heroSection") {
                let _ = el
                    .style()
                    .set_property("--hero-image", &format!("url('{}')", escape_css_url(hero_img)));
            }
            set_html("heroSection", &render_hero_html(&hero, hero_prog.as_ref()));
        } else {
            set_html("heroSection", "");
        }

        set_hidden("continueShelf", continue_empty);
        set_html("continueRow", &continue_html);
        set_html("recommendedRow", &rec_html);

        set_hidden("seriesShelf", !show_collections || series_empty);
        if show_collections {
            set_html("seriesRow", &series_html);
        }
        set_hidden("animationShelf", !show_collections || anim_empty);
        if show_collections {
            set_html("animationRow", &anim_html);
        }
        set_hidden("movieShelf", !show_collections || movie_empty);
        if show_collections {
            set_html("movieRow", &movie_html);
        }

        self.install_shelf_controls();
        set_html("movieGrid", &grid_html);
    }

    fn install_shelf_controls(&self) {
        let doc = document();
        for row_id in [
            "continueRow",
            "recommendedRow",
            "seriesRow",
            "animationRow",
            "movieRow",
        ] {
            let Some(row) = by_id(row_id) else { continue };
            let Some(parent) = row.parent_element() else { continue };
            let Ok(Some(header)) = parent.query_selector(".section-heading") else { continue };
            if header.query_selector(".shelf-arrows").ok().flatten().is_some() {
                continue;
            }
            if let Ok(controls) = doc.create_element("div") {
                controls.set_class_name("shelf-arrows");
                controls.set_inner_html(&format!(
                    "<button type=\"button\" data-row-scroll=\"{row_id}\" data-scroll-direction=\"prev\" aria-label=\"Cuộn phim sang trái\" data-focusable>‹</button>\
                    <button type=\"button\" data-row-scroll=\"{row_id}\" data-scroll-direction=\"next\" aria-label=\"Cuộn phim sang phải\" data-focusable>›</button>"
                ));
                let _ = header.append_child(&controls);
            }
        }
    }

    fn open_detail(
        &self,
        movie_id: &str,
        season_index: Option<usize>,
        episode_index: Option<usize>,
        play: bool,
        replace_route: bool,
        from_popstate: bool,
    ) {
        let movie = {
            let st = self.0.borrow();
            st.movies.iter().find(|m| m.id == movie_id).cloned()
        };
        let Some(movie) = movie else {
            self.show_toast("Không tìm thấy phim.");
            return;
        };

        {
            let mut st = self.0.borrow_mut();
            if is_hidden("detailView") {
                st.last_focused = document().active_element();
            }
            st.active_movie_id = Some(movie.id.clone());
            let (saved_s, saved_e) = get_saved_selection(&movie, st.progress.get(&movie.id));
            st.active_season_index = season_index.unwrap_or(saved_s);
            st.active_episode_index = episode_index.unwrap_or(saved_e);
            st.detail_page = st.active_episode_index / EPISODE_PAGE_SIZE;
        }

        self.hydrate_detail(&movie);
        set_hidden("detailView", false);
        if let Some(dv) = by_id("detailView") {
            dv.set_scroll_top(0);
        }
        if let Some(body) = document().body() {
            let _ = body.class_list().add_1("modal-open");
        }
        self.render_detail_episodes();
        self.render_rating();
        self.render_comments();
        self.render_related_movies();
        self.update_seo(Some(&movie));
        if !from_popstate {
            self.update_route_for_current(false, !replace_route);
        }

        if play {
            self.play_current_selection(from_popstate);
        } else {
            focus_id("playButton");
        }
    }

    fn hydrate_detail(&self, movie: &Movie) {
        let bg_img = if !movie.banner.is_empty() {
            &movie.banner
        } else {
            &movie.thumbnail
        };
        if let Some(bg) = html_el("detailBackdrop") {
            let _ = bg
                .style()
                .set_property("background-image", &format!("url('{}')", escape_css_url(bg_img)));
        }
        if let Some(poster) = img_el("detailPoster") {
            poster.dataset().delete("fallbackApplied");
            poster.set_src(&movie.thumbnail);
            poster.set_alt(&movie.title);
        }
        set_text("detailCategory", &get_movie_category_text(movie));
        set_text("detailTitle", &movie.title);
        set_text("detailOriginalTitle", &movie.original_title);
        set_text(
            "detailDescription",
            if movie.description.is_empty() {
                "Chưa có mô tả."
            } else {
                &movie.description
            },
        );
        let meta_html = {
            let st = self.0.borrow();
            render_detail_meta_html(movie, &st.ratings)
        };
        set_html("detailMeta", &meta_html);
        self.render_favorite_buttons();
        self.render_play_button();
    }

    fn close_detail(&self, from_popstate: bool) {
        if is_hidden("detailView") {
            return;
        }
        set_hidden("detailView", true);
        if let Some(body) = document().body() {
            let _ = body.class_list().remove_1("modal-open");
        }
        let last_focused = {
            let mut st = self.0.borrow_mut();
            st.active_movie_id = None;
            st.last_focused.take()
        };
        self.update_seo(None);
        if !from_popstate {
            self.replace_route();
        }
        let target = last_focused
            .filter(|el| document().contains(Some(el)) && is_visible(el))
            .or_else(|| {
                by_id("movieGrid")
                    .and_then(|g| g.query_selector("[data-focusable]").ok().flatten())
            })
            .or_else(|| by_id("homeButton"));
        focus_el(target.as_ref());
    }

    fn render_favorite_buttons(&self) {
        let active = {
            let st = self.0.borrow();
            st.active_movie_id
                .as_ref()
                .map(|id| st.favorites.iter().any(|f| f == id))
                .unwrap_or(false)
        };
        set_text(
            "favoriteButton",
            if active { "Bỏ yêu thích" } else { "Yêu thích" },
        );
        set_attr("favoriteButton", "aria-pressed", if active { "true" } else { "false" });
        set_text(
            "playerFavoriteButton",
            if active { "♥ Đã lưu" } else { "♡ Lưu phim" },
        );
        set_attr(
            "playerFavoriteButton",
            "aria-pressed",
            if active { "true" } else { "false" },
        );
    }

    fn render_play_button(&self) {
        let (has_ep, has_progress) = {
            let st = self.0.borrow();
            let movie = st
                .active_movie_id
                .as_ref()
                .and_then(|id| st.movies.iter().find(|m| &m.id == id));
            let ep = movie
                .and_then(|m| m.seasons.get(st.active_season_index))
                .and_then(|s| s.episodes.get(st.active_episode_index));
            let prog = movie.map(|m| st.progress.contains_key(&m.id)).unwrap_or(false);
            (ep.is_some(), prog)
        };
        set_disabled("playButton", !has_ep);
        set_text(
            "playButton",
            if has_progress { "Tiếp tục xem" } else { "Xem ngay" },
        );
    }

    fn render_rating(&self) {
        let rating = {
            let st = self.0.borrow();
            st.active_movie_id
                .as_ref()
                .and_then(|id| st.ratings.get(id).copied())
                .unwrap_or(0)
        };
        if self.0.borrow().active_movie_id.is_none() {
            set_html("ratingBox", "");
            return;
        }
        set_html("ratingBox", &render_rating_html(rating));
    }

    fn select_detail_season(&self, index: usize) {
        let valid = {
            let mut st = self.0.borrow_mut();
            let Some(movie) = st
                .active_movie_id
                .as_ref()
                .and_then(|id| st.movies.iter().find(|m| &m.id == id))
                .cloned()
            else {
                return;
            };
            if index >= movie.seasons.len() {
                return;
            }
            st.active_season_index = index;
            let ep_idx = st
                .progress
                .get(&movie.id)
                .filter(|p| {
                    p.season_index == index
                        && p.episode_index < movie.seasons[index].episodes.len()
                })
                .map(|p| p.episode_index)
                .unwrap_or(0);
            st.active_episode_index = ep_idx;
            st.detail_page = ep_idx / EPISODE_PAGE_SIZE;
            true
        };
        if !valid {
            return;
        }
        if let Some(inp) = input_el("episodeJumpInput") {
            inp.set_value("");
        }
        self.render_detail_episodes();
        self.update_route_for_current(false, false);
        let first_ep = by_id("episodeGrid")
            .and_then(|g| g.query_selector("[data-focusable]").ok().flatten());
        let fallback_sel = by_id("seasonQuickSelect");
        focus_el(first_ep.as_ref().or(fallback_sel.as_ref()));
        if let Some(ep_el) = first_ep {
            scroll_into_view(&ep_el, ScrollLogicalPosition::Nearest, false);
        }
    }

    fn jump_to_episode(&self) {
        let wanted = input_el("episodeJumpInput")
            .and_then(|i| i.value().trim().parse::<usize>().ok())
            .unwrap_or(0);
        if wanted < 1 {
            self.show_toast("Hãy nhập số tập hợp lệ.");
            return;
        }
        let found_idx = {
            let mut st = self.0.borrow_mut();
            let Some(movie) = st
                .active_movie_id
                .as_ref()
                .and_then(|id| st.movies.iter().find(|m| &m.id == id))
            else {
                return;
            };
            let Some(season) = movie.seasons.get(st.active_season_index) else { return };
            let idx = season.episodes.iter().enumerate().position(|(pos, ep)| {
                parse_episode_number(&ep.title)
                    .map(|n| n == wanted)
                    .unwrap_or(pos + 1 == wanted)
            });
            if let Some(i) = idx {
                st.active_episode_index = i;
                st.detail_page = i / EPISODE_PAGE_SIZE;
            }
            idx
        };

        let Some(index) = found_idx else {
            self.show_toast(&format!("Phần này chưa có tập {wanted}."));
            return;
        };
        self.render_detail_episodes();
        if let Some(grid) = by_id("episodeGrid") {
            let sel = format!("[data-episode-index=\"{index}\"]");
            if let Some(target) = grid.query_selector(&sel).ok().flatten() {
                focus_el(Some(&target));
                scroll_into_view(&target, ScrollLogicalPosition::Center, false);
            }
        }
    }

    fn render_detail_episodes(&self) {
        let (
            multiple,
            season_count_text,
            quick_opts,
            active_season,
            tabs_html,
            selected_info,
            section_title,
            jump_hidden,
            jump_max,
            total_pages,
            detail_page,
            page_opts,
            range_text,
            grid_html,
        ) = {
            let mut st = self.0.borrow_mut();
            let Some(movie) = st
                .active_movie_id
                .as_ref()
                .and_then(|id| st.movies.iter().find(|m| &m.id == id))
                .cloned()
            else {
                return;
            };
            let multiple = movie.seasons.len() > 1;
            let active_s = clamp_index(st.active_season_index, movie.seasons.len());
            st.active_season_index = active_s;
            let ep_len = movie
                .seasons
                .get(active_s)
                .map(|s| s.episodes.len())
                .unwrap_or(0);
            let total_pages = ep_len.div_ceil(EPISODE_PAGE_SIZE).max(1);
            st.detail_page = st.detail_page.min(total_pages - 1);

            let season_name = movie
                .seasons
                .get(active_s)
                .map(|s| s.name.as_str())
                .unwrap_or("");
            let info = get_season_presentation(season_name);
            let section_title = if ep_len == 1 {
                format!("Xem phim · {}", info.title)
            } else if multiple {
                format!("Danh sách tập · {}", info.title)
            } else {
                "Danh sách tập".to_string()
            };
            let jump_max = movie
                .seasons
                .get(active_s)
                .map(|s| {
                    s.episodes
                        .iter()
                        .enumerate()
                        .map(|(i, ep)| parse_episode_number(&ep.title).unwrap_or(i + 1))
                        .max()
                        .unwrap_or(1)
                })
                .unwrap_or(1);

            let first = st.detail_page * EPISODE_PAGE_SIZE;
            let last = ep_len.min(first + EPISODE_PAGE_SIZE);
            let range_text = if ep_len > 0 {
                format!("{}–{last} / {ep_len}", first + 1)
            } else {
                "0 tập".to_string()
            };

            (
                multiple,
                if multiple {
                    format!("{} phần / bản phát", movie.seasons.len())
                } else {
                    "1 phiên bản".to_string()
                },
                render_season_options_html(&movie),
                active_s,
                render_season_tabs_html(&movie, active_s),
                format!("Đang chọn: {season_name} · {ep_len} tập/video"),
                section_title,
                ep_len <= 1,
                jump_max,
                total_pages,
                st.detail_page,
                render_episode_page_options(ep_len, "Tập "),
                range_text,
                render_detail_episodes_html(
                    &movie,
                    active_s,
                    st.active_episode_index,
                    st.detail_page,
                    st.progress.get(&movie.id),
                ),
            )
        };

        set_hidden("seasonQuickWrap", !multiple);
        set_hidden("seasonTabs", !multiple);
        set_text("seasonCount", &season_count_text);
        set_html("seasonQuickSelect", &quick_opts);
        if let Some(sel) = select_el("seasonQuickSelect") {
            sel.set_value(&active_season.to_string());
        }
        set_html("seasonTabs", &tabs_html);
        set_text("seasonSelectedInfo", &selected_info);
        set_text("episodeSectionTitle", &section_title);
        set_hidden("episodeJumpForm", jump_hidden);
        if let Some(inp) = input_el("episodeJumpInput") {
            inp.set_max(&jump_max.to_string());
        }
        set_hidden("detailEpisodePages", total_pages <= 1);
        set_disabled("detailPagePrev", detail_page == 0);
        set_disabled("detailPageNext", detail_page + 1 >= total_pages);
        set_html("detailPageSelect", &page_opts);
        if let Some(sel) = select_el("detailPageSelect") {
            sel.set_value(&detail_page.to_string());
        }
        set_text("detailEpisodeRange", &range_text);
        set_html("episodeGrid", &grid_html);
        self.render_play_button();

        let cb = Closure::once(|| {
            if let Some(grid) = by_id("episodeGrid") {
                if let Some(cur) = grid
                    .query_selector(".episode-button.current")
                    .ok()
                    .flatten()
                {
                    scroll_into_view(&cur, ScrollLogicalPosition::Nearest, true);
                }
            }
        });
        let _ = window().request_animation_frame(cb.as_ref().unchecked_ref());
        cb.forget();

        if !is_hidden("playerView") {
            self.render_player_view();
        }
    }

    fn render_comments(&self) {
        let html = {
            let st = self.0.borrow();
            match st.active_movie_id.as_ref() {
                None => String::new(),
                Some(id) => {
                    let list = st.comments.get(id).map(|v| v.as_slice()).unwrap_or(&[]);
                    render_comments_html(list)
                }
            }
        };
        set_html("commentList", &html);
    }

    fn render_related_movies(&self) {
        let html = {
            let st = self.0.borrow();
            let Some(movie) = st
                .active_movie_id
                .as_ref()
                .and_then(|id| st.movies.iter().find(|m| &m.id == id))
            else {
                set_html("relatedRow", "");
                return;
            };
            let mut related: Vec<&Movie> = st
                .movies
                .iter()
                .filter(|c| c.id != movie.id && shared_genre_count(movie, c) > 0)
                .collect();
            related.sort_by(|a, b| {
                shared_genre_count(movie, b)
                    .cmp(&shared_genre_count(movie, a))
                    .then_with(|| {
                        trending_score(b, &st.progress, &st.favorites, &st.ratings)
                            .total_cmp(&trending_score(a, &st.progress, &st.favorites, &st.ratings))
                    })
            });
            related.truncate(10);
            if related.is_empty() {
                related = get_trending_movies(&st.movies, &st.progress, &st.favorites, &st.ratings)
                    .into_iter()
                    .filter(|c| c.id != movie.id)
                    .take(10)
                    .collect();
            }
            related
                .iter()
                .map(|m| render_movie_card_html(m, "row", &st.progress, &st.favorites, &st.ratings))
                .collect::<String>()
        };
        set_html("relatedRow", &html);
    }

    fn toggle_favorite(&self) {
        let added = {
            let mut st = self.0.borrow_mut();
            let Some(id) = st.active_movie_id.clone() else { return };
            let added = if let Some(pos) = st.favorites.iter().position(|f| f == &id) {
                st.favorites.remove(pos);
                false
            } else {
                st.favorites.push(id);
                true
            };
            save_json(KEY_FAVORITES, &st.favorites);
            added
        };
        self.show_toast(if added {
            "Đã thêm vào yêu thích."
        } else {
            "Đã bỏ khỏi yêu thích."
        });
        self.render_favorite_buttons();
        self.render_all();
    }

    fn rate_current_movie(&self, value: u8) {
        if !(1..=10).contains(&value) {
            return;
        }
        let movie = {
            let mut st = self.0.borrow_mut();
            let Some(id) = st.active_movie_id.clone() else { return };
            st.ratings.insert(id.clone(), value);
            save_json(KEY_RATINGS, &st.ratings);
            st.movies.iter().find(|m| m.id == id).cloned()
        };
        self.render_rating();
        if let Some(m) = movie {
            self.hydrate_detail(&m);
        }
        self.render_home();
        self.show_toast(&format!("Đã lưu đánh giá {value}/10."));
    }

    fn add_current_comment(&self) {
        let Some(inp) = input_el("commentInput") else { return };
        let body = inp.value().trim().to_string();
        if body.is_empty() {
            return;
        }
        {
            let mut st = self.0.borrow_mut();
            let Some(id) = st.active_movie_id.clone() else { return };
            let now = now_ms();
            st.comments.entry(id).or_default().push(Comment {
                id: format!("comment-{}", now as u64),
                body,
                created_at: now,
            });
            save_json(KEY_COMMENTS, &st.comments);
        }
        inp.set_value("");
        self.render_comments();
    }

    fn clear_movie_progress(&self) {
        {
            let mut st = self.0.borrow_mut();
            let Some(id) = st.active_movie_id.clone() else { return };
            st.progress.remove(&id);
            st.history.retain(|h| h.movie_id != id);
            save_json(KEY_PROGRESS, &st.progress);
            save_json(KEY_HISTORY, &st.history);
            st.active_season_index = 0;
            st.active_episode_index = 0;
        }
        self.render_all();
        self.render_detail_episodes();
        self.show_toast("Đã xóa tiến trình của phim này.");
    }

    fn play_current_selection(&self, from_popstate: bool) {
        let (movie, ep_url, ep_title) = {
            let st = self.0.borrow();
            let Some(movie) = st
                .active_movie_id
                .as_ref()
                .and_then(|id| st.movies.iter().find(|m| &m.id == id))
                .cloned()
            else {
                return;
            };
            let Some(ep) = movie
                .seasons
                .get(st.active_season_index)
                .and_then(|s| s.episodes.get(st.active_episode_index))
                .cloned()
            else {
                return;
            };
            (movie, ep.video_url, ep.title)
        };

        self.clear_playback_timers();
        {
            let mut st = self.0.borrow_mut();
            st.last_progress_persist_at = 0.0;
            if is_hidden("playerView") {
                st.player_list_open = false;
                if let Some(pv) = by_id("playerView") {
                    pv.set_scroll_top(0);
                }
            }
            st.player_browse_season_index = st.active_season_index;
            st.player_page = st.active_episode_index / EPISODE_PAGE_SIZE;
        }
        set_hidden("playerView", false);
        if let Some(body) = document().body() {
            let _ = body.class_list().add_1("player-open");
        }
        self.update_player_list_toggle();
        self.render_player_view();
        self.load_episode_source(&ep_url);
        self.mark_current_episode_progress(false, true);
        self.update_live_progress_ui();
        self.add_history_entry(&movie.id, &ep_title, false);
        if !from_popstate {
            self.update_route_for_current(true, true);
        }
        self.start_progress_timer();
        self.show_player_controls(false);
        focus_id("playerCloseButton");
    }

    fn update_player_list_toggle(&self) {
        let open = self.0.borrow().player_list_open;
        if let Some(sb) = by_id("watchSidebar") {
            let _ = sb.class_list().toggle_with_force("open-mobile", open);
        }
        set_attr(
            "playerEpisodeToggle",
            "aria-expanded",
            if open { "true" } else { "false" },
        );
        set_text(
            "playerEpisodeToggle",
            if open {
                "✕ Đóng danh sách"
            } else {
                "☷ Danh sách tập"
            },
        );
    }

    fn render_player_view(&self) {
        let (
            kicker,
            title,
            meta,
            poster,
            season_subtitle,
            ep_count_text,
            prev_disabled,
            next_disabled,
            season_opts,
            browse_season,
            total_pages,
            player_page,
            page_opts,
            range_text,
            list_html,
        ) = {
            let mut st = self.0.borrow_mut();
            let Some(movie) = st
                .active_movie_id
                .as_ref()
                .and_then(|id| st.movies.iter().find(|m| &m.id == id))
                .cloned()
            else {
                return;
            };
            let Some(ep) = movie
                .seasons
                .get(st.active_season_index)
                .and_then(|s| s.episodes.get(st.active_episode_index))
                .cloned()
            else {
                return;
            };
            let season_name = movie
                .seasons
                .get(st.active_season_index)
                .map(|s| s.name.clone())
                .unwrap_or_else(|| "Mùa 1".into());
            let ep_label = readable_episode_title(Some(&ep), st.active_episode_index);
            let mut meta_parts = vec![ep_label.clone(), season_name.clone()];
            if let Some(y) = movie.year {
                meta_parts.push(y.to_string());
            }
            meta_parts.push(get_movie_category_text(&movie));

            let kicker = movie
                .genres
                .first()
                .cloned()
                .unwrap_or_else(|| "Đang xem".into());
            let player_title = if is_single_film(&movie) {
                movie.title.clone()
            } else {
                format!("{} · {ep_label}", movie.title)
            };
            let prev_disabled =
                get_relative_episode(&movie, st.active_season_index, st.active_episode_index, -1)
                    .is_none();
            let next_disabled =
                get_relative_episode(&movie, st.active_season_index, st.active_episode_index, 1)
                    .is_none();

            st.player_browse_season_index =
                clamp_index(st.player_browse_season_index, movie.seasons.len());
            let browse_s = st.player_browse_season_index;
            let list_len = movie
                .seasons
                .get(browse_s)
                .map(|s| s.episodes.len())
                .unwrap_or(0);
            let pages = list_len.div_ceil(EPISODE_PAGE_SIZE).max(1);
            st.player_page = st.player_page.min(pages - 1);
            let first = st.player_page * EPISODE_PAGE_SIZE;
            let last = list_len.min(first + EPISODE_PAGE_SIZE);
            let range_text = if list_len > 0 {
                format!("{}–{last} / {list_len}", first + 1)
            } else {
                "0 tập".to_string()
            };
            let season_opts: String = movie
                .seasons
                .iter()
                .enumerate()
                .map(|(i, s)| {
                    format!(
                        "<option value=\"{i}\">{} ({})</option>",
                        escape_html(&s.name),
                        s.episodes.len()
                    )
                })
                .collect();

            (
                kicker,
                player_title,
                meta_parts.join(" · "),
                if movie.thumbnail.is_empty() {
                    "logo.svg".to_string()
                } else {
                    movie.thumbnail.clone()
                },
                season_name,
                format_episode_summary(&movie),
                prev_disabled,
                next_disabled,
                season_opts,
                browse_s,
                pages,
                st.player_page,
                render_episode_page_options(list_len, ""),
                range_text,
                render_player_episodes_html(
                    &movie,
                    browse_s,
                    st.active_season_index,
                    st.active_episode_index,
                    st.player_page,
                    st.progress.get(&movie.id),
                ),
            )
        };

        set_text("playerKicker", &kicker);
        set_text("playerTitle", &title);
        set_text("playerMeta", &meta);
        if let Some(img) = img_el("playerChannelPoster") {
            img.dataset().delete("fallbackApplied");
            img.set_src(&poster);
            img.set_alt("");
        }
        set_text("playerChannelSubtitle", &season_subtitle);
        self.render_favorite_buttons();
        self.update_live_progress_ui();
        set_text("playerEpisodeCount", &ep_count_text);
        set_disabled("playerPrevButton", prev_disabled);
        set_disabled("playerNextButton", next_disabled);

        set_html("playerSeasonSelect", &season_opts);
        if let Some(sel) = select_el("playerSeasonSelect") {
            sel.set_value(&browse_season.to_string());
        }
        set_hidden("playerEpisodePages", total_pages <= 1);
        set_disabled("playerPagePrev", player_page == 0);
        set_disabled("playerPageNext", player_page + 1 >= total_pages);
        set_html("playerPageSelect", &page_opts);
        if let Some(sel) = select_el("playerPageSelect") {
            sel.set_value(&player_page.to_string());
        }
        set_text("playerEpisodeRange", &range_text);
        set_html("playerEpisodeList", &list_html);

        let cb = Closure::once(|| {
            if let Some(list) = by_id("playerEpisodeList") {
                if let Some(cur) = list
                    .query_selector(".watch-episode-button.current")
                    .ok()
                    .flatten()
                {
                    scroll_into_view(&cur, ScrollLogicalPosition::Nearest, false);
                }
            }
        });
        let _ = window().request_animation_frame(cb.as_ref().unchecked_ref());
        cb.forget();
    }

    fn load_episode_source(&self, raw_url: &str) {
        let (resume_secs, expected_identity) = {
            let st = self.0.borrow();
            let id = st.active_movie_id.clone().unwrap_or_default();
            let secs = self.get_stored_current_time_inner(
                &st,
                &id,
                st.active_season_index,
                st.active_episode_index,
            );
            (
                secs,
                format!("{id}:{}:{}", st.active_season_index, st.active_episode_index),
            )
        };
        let source_url = normalize_source_url(raw_url, resume_secs);

        self.teardown_hls();
        if let Some(video) = video_el("videoPlayer") {
            let _ = video.pause();
            let _ = video.remove_attribute("src");
            video.set_hidden(true);
            video.load();
        }
        if let Some(iframe) = iframe_el("iframePlayer") {
            iframe.set_hidden(true);
            iframe.set_src("about:blank");
        }
        set_hidden("playerEmbedButton", true);
        set_hidden("playerMarkDoneButton", true);

        if source_url.is_empty() || !is_valid_url(&source_url) {
            self.show_toast("Tập này chưa có link video hợp lệ.");
            return;
        }

        if is_embed_url(&source_url) {
            if let Some(iframe) = iframe_el("iframePlayer") {
                iframe.set_hidden(false);
                iframe.set_src(&source_url);
            }
            set_hidden("playerEmbedButton", false);
            set_hidden("playerMarkDoneButton", false);
            self.update_live_progress_ui();
            return;
        }

        let Some(video) = video_el("videoPlayer") else { return };
        video.set_hidden(false);
        set_hidden("playerMarkDoneButton", true);
        self.update_live_progress_ui();

        if is_hls_url(&source_url) {
            let native_hls = video.can_play_type("application/vnd.apple.mpegurl");
            if !native_hls.is_empty() {
                video.set_src(&source_url);
            } else if hls_is_supported() {
                self.attach_hls_stream(&source_url, 45);
            } else {
                let app = self.clone();
                let url_clone = source_url.clone();
                load_hls_library(
                    move || {
                        if is_hidden("playerView")
                            || app.current_episode_identity() != expected_identity
                        {
                            return;
                        }
                        if !hls_is_supported() {
                            app.show_toast("Trình duyệt TV này chưa hỗ trợ HLS.");
                            return;
                        }
                        app.teardown_hls();
                        app.attach_hls_stream(&url_clone, 20);
                        app.try_play_video(false);
                    },
                    {
                        let app_err = self.clone();
                        move || {
                            app_err.show_toast("Không tải được HLS. Hãy kiểm tra kết nối mạng.");
                        }
                    },
                );
                return;
            }
        } else {
            video.set_src(&source_url);
        }

        self.try_play_video(true);
    }

    fn try_play_video(&self, show_autoplay_toast: bool) {
        let Some(video) = video_el("videoPlayer") else { return };
        if let Ok(promise) = video.play() {
            let app = self.clone();
            spawn_local(async move {
                if JsFuture::from(promise).await.is_err() {
                    app.show_player_controls(true);
                    if show_autoplay_toast {
                        app.show_toast(
                            "Nếu trình duyệt chặn tự phát, hãy bấm nút Play gốc của video.",
                        );
                    }
                }
            });
        }
    }

    fn attach_hls_stream(&self, source_url: &str, max_buffer: u32) {
        let Some(video) = video_el("videoPlayer") else { return };
        let Some(hls) = create_hls_instance(max_buffer) else { return };

        // Attach HLS fatal error recovery handler
        if let Ok(hls_ns) = Reflect::get(&window(), &JsValue::from_str("Hls")) {
            if let Ok(events) = Reflect::get(&hls_ns, &JsValue::from_str("Events")) {
                if let Ok(err_event) = Reflect::get(&events, &JsValue::from_str("ERROR")) {
                    let error_types =
                        Reflect::get(&hls_ns, &JsValue::from_str("ErrorTypes")).ok();
                    let net_type = error_types
                        .as_ref()
                        .and_then(|t| Reflect::get(t, &JsValue::from_str("NETWORK_ERROR")).ok());
                    let media_type = error_types
                        .as_ref()
                        .and_then(|t| Reflect::get(t, &JsValue::from_str("MEDIA_ERROR")).ok());
                    let app = self.clone();
                    let hls_ref = hls.clone();
                    let mut net_tried = false;
                    let mut media_tried = false;
                    let cb = Closure::wrap(Box::new(move |_evt: JsValue, data: JsValue| {
                        let fatal = Reflect::get(&data, &JsValue::from_str("fatal"))
                            .ok()
                            .and_then(|v| v.as_bool())
                            .unwrap_or(false);
                        if !fatal {
                            return;
                        }
                        let dtype = Reflect::get(&data, &JsValue::from_str("type")).ok();
                        if dtype.is_some() && dtype == net_type && !net_tried {
                            net_tried = true;
                            hls_call_0(&hls_ref, "startLoad");
                            return;
                        }
                        if dtype.is_some() && dtype == media_type && !media_tried {
                            media_tried = true;
                            hls_call_0(&hls_ref, "recoverMediaError");
                            return;
                        }
                        app.teardown_hls();
                        app.show_player_controls(true);
                        app.show_toast(
                            "Luồng video HLS gặp lỗi. Hãy thử lại hoặc chọn bản phát khác.",
                        );
                    }) as Box<dyn FnMut(JsValue, JsValue)>);

                    if let Ok(on_fn) = Reflect::get(&hls, &JsValue::from_str("on")) {
                        if let Ok(func) = on_fn.dyn_into::<Function>() {
                            let _ = func.call2(&hls, &err_event, cb.as_ref().unchecked_ref());
                        }
                    }
                    cb.forget();
                }
            }
        }

        hls_call_1(&hls, "loadSource", &JsValue::from_str(source_url));
        hls_call_1(&hls, "attachMedia", &video.into());
        self.0.borrow_mut().hls = Some(hls);
    }

    fn teardown_hls(&self) {
        let hls = self.0.borrow_mut().hls.take();
        if let Some(instance) = hls {
            hls_call_0(&instance, "destroy");
        }
    }

    fn start_progress_timer(&self) {
        if let Some(id) = self.0.borrow_mut().progress_timer.take() {
            window().clear_interval_with_handle(id);
        }
        let app = self.clone();
        let cb = Closure::wrap(Box::new(move || {
            if !is_hidden("playerView") && !is_hidden("videoPlayer") {
                app.save_current_playback_time(true);
            }
        }) as Box<dyn FnMut()>);
        if let Ok(id) = window().set_interval_with_callback_and_timeout_and_arguments_0(
            cb.as_ref().unchecked_ref::<Function>(),
            5000,
        ) {
            self.0.borrow_mut().progress_timer = Some(id);
        }
        cb.forget();
    }

    fn restore_playback_time(&self) {
        if is_hidden("videoPlayer") {
            return;
        }
        let seconds = {
            let st = self.0.borrow();
            let Some(id) = st.active_movie_id.as_ref() else { return };
            self.get_stored_current_time_inner(
                &st,
                id,
                st.active_season_index,
                st.active_episode_index,
            )
        };
        let duration = get_finite_video_duration();
        if seconds > 5 && duration > 0.0 && (seconds as f64) < duration - 8.0 {
            if let Some(video) = video_el("videoPlayer") {
                video.set_current_time(seconds as f64);
            }
        }
        self.update_live_progress_ui();
    }

    fn save_current_playback_time(&self, force: bool) {
        if is_hidden("playerView") || is_hidden("videoPlayer") {
            return;
        }
        if get_finite_video_duration() <= 0.0 {
            self.update_live_progress_ui();
            return;
        }
        self.mark_current_episode_progress(false, force);
    }

    fn mark_current_episode_progress(&self, is_watched: bool, force_save: bool) {
        let should_update = {
            let Ok(mut st) = self.0.try_borrow_mut() else {
                return;
            };
            let Some(movie) = st
                .active_movie_id
                .as_ref()
                .and_then(|id| st.movies.iter().find(|m| &m.id == id))
                .cloned()
            else {
                return;
            };
            let s_idx = st.active_season_index;
            let e_idx = st.active_episode_index;
            let existing = st.progress.get(&movie.id).cloned().unwrap_or_default();
            let mut watched = existing.watched.clone();
            let mut positions = existing.episode_positions.clone();

            if positions.is_empty()
                && existing.duration > 0
                && !is_embed_url(get_episode_source(
                    &movie,
                    existing.season_index,
                    existing.episode_index,
                ))
            {
                positions.insert(
                    episode_key(existing.season_index, existing.episode_index),
                    EpisodePosition {
                        current_time: existing.current_time,
                        duration: existing.duration,
                        updated_at: existing.updated_at,
                    },
                );
            }

            let key = episode_key(s_idx, e_idx);
            let stored = get_saved_episode_position(&existing, s_idx, e_idx);
            let is_native = !is_hidden("playerView") && !is_hidden("videoPlayer");
            let actual_dur = if is_native {
                get_finite_video_duration()
            } else {
                0.0
            };
            let mut current_time = stored.as_ref().map(|p| p.current_time as f64).unwrap_or(0.0);
            let mut duration = stored.as_ref().map(|p| p.duration as f64).unwrap_or(0.0);
            let now = now_ms();

            if actual_dur > 0.0 {
                duration = actual_dur;
                let vid_t = video_el("videoPlayer")
                    .map(|v| v.current_time())
                    .unwrap_or(0.0);
                current_time = vid_t.clamp(0.0, duration);
                positions.insert(
                    key.clone(),
                    EpisodePosition {
                        current_time: current_time.floor() as u64,
                        duration: duration.floor() as u64,
                        updated_at: now,
                    },
                );
            }
            if is_watched {
                watched.insert(key.clone(), true);
                if duration > 0.0 {
                    current_time = duration;
                    positions.insert(
                        key,
                        EpisodePosition {
                            current_time: duration.floor() as u64,
                            duration: duration.floor() as u64,
                            updated_at: now,
                        },
                    );
                }
            }

            let is_embed = is_embed_url(get_episode_source(&movie, s_idx, e_idx));
            st.progress.insert(
                movie.id.clone(),
                MovieProgress {
                    season_index: s_idx,
                    episode_index: e_idx,
                    current_time: current_time.floor() as u64,
                    duration: duration.floor() as u64,
                    updated_at: now,
                    watched,
                    episode_positions: positions,
                    source_type: if is_embed {
                        "embed".to_string()
                    } else {
                        "native".to_string()
                    },
                },
            );

            if force_save || is_watched || (now - st.last_progress_persist_at) > 3500.0 {
                st.last_progress_persist_at = now;
                save_json(KEY_PROGRESS, &st.progress);
            }
            true
        };
        if should_update {
            self.update_live_progress_ui();
        }
    }

    fn update_live_progress_ui(&self) {
        let Ok(st) = self.0.try_borrow() else { return };
        let Some(movie) = st
            .active_movie_id
            .as_ref()
            .and_then(|id| st.movies.iter().find(|m| &m.id == id))
        else {
            return;
        };
        let s_idx = st.active_season_index;
        let e_idx = st.active_episode_index;
        let saved = st.progress.get(&movie.id);
        let key = episode_key(s_idx, e_idx);
        let viewed = saved
            .and_then(|p| p.watched.get(&key).copied())
            .unwrap_or(false);
        let dur_live = get_finite_video_duration();
        let trackable = !is_hidden("playerView") && !is_hidden("videoPlayer") && dur_live > 0.0;
        let position = saved.and_then(|p| get_saved_episode_position(p, s_idx, e_idx));
        let seconds = if trackable {
            video_el("videoPlayer")
                .map(|v| v.current_time())
                .unwrap_or(0.0)
        } else {
            position.as_ref().map(|p| p.current_time as f64).unwrap_or(0.0)
        };
        let duration = if trackable {
            dur_live
        } else {
            position.as_ref().map(|p| p.duration as f64).unwrap_or(0.0)
        };
        let is_embed = is_embed_url(get_episode_source(movie, s_idx, e_idx));
        let mut pct = get_episode_progress(movie, saved, s_idx, e_idx);
        if trackable {
            pct = ((seconds / duration) * 100.0).floor().clamp(0.0, 100.0) as u8;
        }
        let known = duration > 0.0 && !is_embed;
        let bar_pct = if viewed { 100 } else { pct };

        if let Some(fill) = html_el("playerProgressFill") {
            let _ = fill.style().set_property("width", &format!("{bar_pct}%"));
        }
        set_attr("playerProgressTrack", "aria-valuenow", &bar_pct.to_string());
        set_hidden("playerProgressTrack", !known && !viewed);
        set_text(
            "playerProgressClock",
            &if known {
                format!(
                    "{} / {}",
                    format_playback_clock(seconds),
                    format_playback_clock(duration)
                )
            } else {
                "--:-- / --:--".to_string()
            },
        );
        set_text(
            "playerProgressStatus",
            &if viewed {
                "Đã xem xong tập này".to_string()
            } else if known {
                format!("Đã xem {pct}%")
            } else if is_embed {
                "Video nhúng · chưa có thời gian xem".to_string()
            } else {
                "Đang lấy thời lượng video…".to_string()
            },
        );
        set_text(
            "playerProgressHint",
            if is_embed {
                "Nguồn nhúng không chia sẻ thời gian xem. Bấm “Đã xem xong” khi kết thúc tập để chuyển tiếp."
            } else {
                "Tiến độ được cập nhật theo thời gian phát thật và lưu riêng từng tập trên thiết bị."
            },
        );

        let status = get_episode_status(movie, saved, s_idx, e_idx);
        let season_name = movie
            .seasons
            .get(s_idx)
            .map(|s| s.name.as_str())
            .unwrap_or("");
        update_ep_progress_dom(
            "episodeGrid",
            &format!("[data-season-index=\"{s_idx}\"][data-episode-index=\"{e_idx}\"]"),
            bar_pct,
            &status,
            season_name,
        );
        update_ep_progress_dom(
            "playerEpisodeList",
            &format!("[data-player-season=\"{s_idx}\"][data-player-episode=\"{e_idx}\"]"),
            bar_pct,
            &status,
            season_name,
        );

        if let Some(row) = by_id("continueRow") {
            let sel = format!("[data-movie-id=\"{}\"]", escape_selector_attr(&movie.id));
            if let Some(card) = row.query_selector(&sel).ok().flatten() {
                if let Some(bar) = card
                    .query_selector(".continue-progress")
                    .ok()
                    .flatten()
                    .and_then(|e| e.dyn_into::<HtmlElement>().ok())
                {
                    let _ = bar.style().set_property("width", &format!("{bar_pct}%"));
                }
            }
        }
    }

    fn current_episode_identity(&self) -> String {
        let st = self.0.borrow();
        format!(
            "{}:{}:{}",
            st.active_movie_id.as_deref().unwrap_or(""),
            st.active_season_index,
            st.active_episode_index
        )
    }

    fn cancel_auto_next(&self) {
        let (t, iv) = {
            let mut st = self.0.borrow_mut();
            st.auto_next_origin = None;
            (st.auto_next_timer.take(), st.auto_next_interval.take())
        };
        if let Some(id) = t {
            window().clear_timeout_with_handle(id);
        }
        if let Some(id) = iv {
            window().clear_interval_with_handle(id);
        }
        set_hidden("autoNextBanner", true);
    }

    fn schedule_auto_next(&self) -> bool {
        let next_title = {
            let st = self.0.borrow();
            let Some(movie) = st
                .active_movie_id
                .as_ref()
                .and_then(|id| st.movies.iter().find(|m| &m.id == id))
            else {
                return false;
            };
            let Some(rel) =
                get_relative_episode(movie, st.active_season_index, st.active_episode_index, 1)
            else {
                return false;
            };
            let ep = movie
                .seasons
                .get(rel.season_index)
                .and_then(|s| s.episodes.get(rel.episode_index));
            readable_episode_title(ep, rel.episode_index)
        };

        self.cancel_auto_next();
        let origin = self.current_episode_identity();
        self.0.borrow_mut().auto_next_origin = Some(origin.clone());
        let deadline = now_ms() + 5000.0;

        set_text("autoNextTitle", &format!("Tiếp theo: {next_title}"));
        set_text("autoNextCountdown", "Tự chuyển sau 5 giây");
        set_hidden("autoNextBanner", false);

        let app_tick = self.clone();
        let origin_tick = origin.clone();
        let tick_cb = Closure::wrap(Box::new(move || {
            let same_origin = app_tick.0.borrow().auto_next_origin.as_deref()
                == Some(origin_tick.as_str());
            if !same_origin
                || is_hidden("playerView")
                || app_tick.current_episode_identity() != origin_tick
            {
                app_tick.cancel_auto_next();
                return;
            }
            let secs = ((deadline - now_ms()) / 1000.0).ceil().max(0.0) as u32;
            set_text("autoNextCountdown", &format!("Tự chuyển sau {secs} giây"));
        }) as Box<dyn FnMut()>);
        if let Ok(iv) = window().set_interval_with_callback_and_timeout_and_arguments_0(
            tick_cb.as_ref().unchecked_ref::<Function>(),
            250,
        ) {
            self.0.borrow_mut().auto_next_interval = Some(iv);
        }
        tick_cb.forget();

        let app_go = self.clone();
        let go_cb = Closure::once(move || {
            let same_origin =
                app_go.0.borrow().auto_next_origin.as_deref() == Some(origin.as_str());
            if !same_origin
                || is_hidden("playerView")
                || app_go.current_episode_identity() != origin
            {
                return;
            }
            app_go.cancel_auto_next();
            app_go.play_next_episode();
        });
        if let Ok(tid) = window().set_timeout_with_callback_and_timeout_and_arguments_0(
            go_cb.as_ref().unchecked_ref::<Function>(),
            5000,
        ) {
            self.0.borrow_mut().auto_next_timer = Some(tid);
        }
        go_cb.forget();
        true
    }

    fn handle_episode_ended(&self, reason: &str) {
        if is_hidden("playerView") || (reason != "video-ended" && reason != "iframe-confirmed") {
            return;
        }
        let (movie_id, ep_title, autoplay, has_next) = {
            let st = self.0.borrow();
            if st.auto_next_origin.is_some() {
                return;
            }
            let Some(movie) = st
                .active_movie_id
                .as_ref()
                .and_then(|id| st.movies.iter().find(|m| &m.id == id))
            else {
                return;
            };
            let Some(ep) = movie
                .seasons
                .get(st.active_season_index)
                .and_then(|s| s.episodes.get(st.active_episode_index))
            else {
                return;
            };
            let next =
                get_relative_episode(movie, st.active_season_index, st.active_episode_index, 1)
                    .is_some();
            (movie.id.clone(), ep.title.clone(), st.settings.autoplay, next)
        };

        self.mark_current_episode_progress(true, true);
        self.add_history_entry(&movie_id, &ep_title, true);
        self.render_all();
        self.render_detail_episodes();
        if autoplay && has_next && self.schedule_auto_next() {
            return;
        }
        self.show_finished_modal();
    }

    fn play_next_episode(&self) {
        self.cancel_auto_next();
        let next = {
            let mut st = self.0.borrow_mut();
            let Some(movie) = st
                .active_movie_id
                .as_ref()
                .and_then(|id| st.movies.iter().find(|m| &m.id == id))
                .cloned()
            else {
                return;
            };
            let rel =
                get_relative_episode(&movie, st.active_season_index, st.active_episode_index, 1);
            if let Some(ref r) = rel {
                st.active_season_index = r.season_index;
                st.active_episode_index = r.episode_index;
                st.detail_page = r.episode_index / EPISODE_PAGE_SIZE;
            }
            rel
        };
        if next.is_none() {
            self.show_finished_modal();
            return;
        }
        self.render_detail_episodes();
        self.play_current_selection(false);
    }

    fn play_previous_episode(&self) {
        self.cancel_auto_next();
        let prev = {
            let mut st = self.0.borrow_mut();
            let Some(movie) = st
                .active_movie_id
                .as_ref()
                .and_then(|id| st.movies.iter().find(|m| &m.id == id))
                .cloned()
            else {
                return;
            };
            let rel =
                get_relative_episode(&movie, st.active_season_index, st.active_episode_index, -1);
            if let Some(ref r) = rel {
                st.active_season_index = r.season_index;
                st.active_episode_index = r.episode_index;
                st.detail_page = r.episode_index / EPISODE_PAGE_SIZE;
            }
            rel
        };
        if prev.is_none() {
            self.show_toast("Đây là tập đầu tiên.");
            return;
        }
        self.render_detail_episodes();
        self.play_current_selection(false);
    }

    fn show_finished_modal(&self) {
        self.cancel_auto_next();
        self.clear_playback_timers();
        set_hidden("finishedModal", false);
        focus_id("replayButton");
    }

    fn close_player(&self, from_popstate: bool) {
        if is_hidden("playerView") {
            return;
        }
        self.cancel_auto_next();
        self.save_current_playback_time(true);
        self.mark_current_episode_progress(false, true);
        self.clear_playback_timers();
        self.teardown_hls();

        if let Some(video) = video_el("videoPlayer") {
            let _ = video.pause();
            let _ = video.remove_attribute("src");
            video.set_hidden(true);
            video.load();
        }
        if let Some(iframe) = iframe_el("iframePlayer") {
            iframe.set_src("about:blank");
            iframe.set_hidden(true);
        }
        set_hidden("playerView", true);
        self.0.borrow_mut().player_list_open = false;
        self.update_player_list_toggle();
        if let Some(pv) = by_id("playerView") {
            let _ = pv.class_list().remove_1("controls-hidden");
        }
        if let Some(body) = document().body() {
            let _ = body.class_list().remove_1("player-open");
        }
        unlock_screen_orientation();
        exit_fullscreen();
        self.render_all();
        if !is_hidden("detailView") {
            self.render_detail_episodes();
        }
        if !from_popstate {
            self.update_route_for_current(false, false);
        }
        if !is_hidden("detailView") {
            focus_id("playButton");
        } else {
            let target = by_id("movieGrid")
                .and_then(|g| g.query_selector("[data-focusable]").ok().flatten())
                .or_else(|| by_id("homeButton"));
            focus_el(target.as_ref());
        }
    }

    fn clear_playback_timers(&self) {
        let (t1, t2, iv, pt, ct) = {
            let mut st = self.0.borrow_mut();
            st.auto_next_origin = None;
            (
                st.auto_next_timer.take(),
                st.auto_next_interval.take(),
                st.progress_timer.take(),
                st.player_controls_timer.take(),
                None::<i32>,
            )
        };
        let _ = ct;
        if let Some(id) = t1 {
            window().clear_timeout_with_handle(id);
        }
        if let Some(id) = t2 {
            window().clear_interval_with_handle(id);
        }
        if let Some(id) = iv {
            window().clear_interval_with_handle(id);
        }
        if let Some(id) = pt {
            window().clear_timeout_with_handle(id);
        }
        set_hidden("autoNextBanner", true);
    }

    fn show_player_controls(&self, keep_visible: bool) {
        if is_hidden("playerView") {
            return;
        }
        if let Some(pv) = by_id("playerView") {
            let _ = pv.class_list().remove_1("controls-hidden");
        }
        if let Some(id) = self.0.borrow_mut().player_controls_timer.take() {
            window().clear_timeout_with_handle(id);
        }
        if keep_visible || controls_have_focus() || !should_auto_hide_controls() {
            return;
        }
        let app = self.clone();
        let cb = Closure::once(move || {
            app.0.borrow_mut().player_controls_timer = None;
            if should_auto_hide_controls() && !controls_have_focus() {
                if let Some(pv) = by_id("playerView") {
                    let _ = pv.class_list().add_1("controls-hidden");
                }
            }
        });
        if let Ok(id) = window().set_timeout_with_callback_and_timeout_and_arguments_0(
            cb.as_ref().unchecked_ref::<Function>(),
            2600,
        ) {
            self.0.borrow_mut().player_controls_timer = Some(id);
        }
        cb.forget();
    }

    fn enter_landscape_playback(&self, show_hint: bool) {
        self.show_player_controls(false);
        let Some(pv) = by_id("playerView") else { return };
        let fs_promise = request_fullscreen(&pv);
        let app = self.clone();
        spawn_local(async move {
            if let Some(p) = fs_promise {
                let _ = JsFuture::from(p).await;
            }
            match lock_landscape_orientation() {
                Ok(Some(p)) => {
                    if JsFuture::from(p).await.is_err() && show_hint {
                        app.show_toast("Hãy cho phép toàn màn hình để xoay ngang.");
                    }
                }
                Ok(None) => {}
                Err(msg) => {
                    if show_hint {
                        app.show_toast(msg);
                    }
                }
            }
        });
    }

    fn run_smart_search(&self) {
        let query = input_el("searchInput")
            .map(|i| i.value().trim().to_string())
            .unwrap_or_default();
        if query.is_empty() {
            self.0.borrow_mut().active_smart_result = None;
            self.render_home();
            return;
        }
        let (movies, active_movie, favorites, history, ratings) = {
            let mut st = self.0.borrow_mut();
            st.smart_search_busy = true;
            let active = st
                .active_movie_id
                .as_ref()
                .and_then(|id| st.movies.iter().find(|m| &m.id == id))
                .cloned();
            (
                st.movies.clone(),
                active,
                st.favorites.clone(),
                st.history.clone(),
                st.ratings.clone(),
            )
        };
        self.render_home();

        let app = self.clone();
        spawn_local(async move {
            let (ids, note) =
                groq::smart_search(query.clone(), movies, active_movie, favorites, history, ratings)
                    .await;
            {
                let mut st = app.0.borrow_mut();
                st.active_smart_result = Some(SmartSearchResult {
                    query,
                    movie_ids: ids,
                    note: note.clone(),
                });
                st.active_category = "all".to_string();
                st.smart_search_busy = false;
            }
            app.render_all();
            app.show_toast(&note);
        });
    }

    fn close_side_panels(&self, except: &str) {
        for (name, panel_id, btn_id) in [
            ("assistant", "assistantPanel", "assistantButton"),
            ("admin", "adminPanel", "adminButton"),
            ("history", "historyPanel", "historyButton"),
        ] {
            if name != except {
                set_hidden(panel_id, true);
                if let Some(btn) = by_id(btn_id) {
                    let _ = btn.class_list().remove_1("active");
                }
            }
        }
    }

    fn open_assistant(&self) {
        self.close_side_panels("assistant");
        set_hidden("assistantPanel", false);
        if let Some(btn) = by_id("assistantButton") {
            let _ = btn.class_list().add_1("active");
        }
        if let Some(log) = by_id("chatLog") {
            if log.child_element_count() == 0 {
                self.add_chat_message(
                    "assistant",
                    "Mình có thể gợi ý phim theo mood, tóm tắt nội dung, giải thích thứ tự xem series, hoặc trả lời cách dùng website. Nếu chưa nhập Groq key, mình dùng AI offline ngay trong trình duyệt (Rust/WASM).",
                    false,
                );
            }
        }
        focus_id("chatInput");
    }

    fn close_assistant(&self) {
        set_hidden("assistantPanel", true);
        if let Some(btn) = by_id("assistantButton") {
            let _ = btn.class_list().remove_1("active");
        }
        focus_id("assistantButton");
    }

    fn submit_chat_prompt(&self) {
        let Some(ta) = textarea_el("chatInput") else { return };
        let prompt = ta.value().trim().to_string();
        if prompt.is_empty() {
            return;
        }
        ta.set_value("");
        self.add_chat_message("user", &prompt, false);
        self.add_chat_message("assistant", "Đang suy nghĩ...", true);

        let (movies, active_movie, favorites, history, ratings) = {
            let st = self.0.borrow();
            let active = st
                .active_movie_id
                .as_ref()
                .and_then(|id| st.movies.iter().find(|m| &m.id == id))
                .cloned();
            (
                st.movies.clone(),
                active,
                st.favorites.clone(),
                st.history.clone(),
                st.ratings.clone(),
            )
        };
        let app = self.clone();
        spawn_local(async move {
            let reply = groq::assistant_reply(
                prompt,
                movies,
                active_movie,
                favorites,
                history,
                ratings,
                current_year(),
            )
            .await;
            app.replace_pending_chat(&reply);
        });
    }

    fn add_chat_message(&self, role: &str, message: &str, pending: bool) {
        let Some(log) = by_id("chatLog") else { return };
        if let Ok(article) = document().create_element("article") {
            article.set_class_name(&format!("chat-message {role}"));
            if pending {
                let _ = article.set_attribute("data-pending", "true");
            }
            article.set_text_content(Some(message));
            let _ = log.append_child(&article);
            log.set_scroll_top(log.scroll_height());
        }
    }

    fn replace_pending_chat(&self, message: &str) {
        let Some(log) = by_id("chatLog") else { return };
        if let Some(pending) = log
            .query_selector("[data-pending='true']")
            .ok()
            .flatten()
        {
            let _ = pending.remove_attribute("data-pending");
            pending.set_text_content(Some(message));
        } else {
            self.add_chat_message("assistant", message, false);
        }
        log.set_scroll_top(log.scroll_height());
    }

    fn open_admin(&self) {
        self.close_side_panels("admin");
        set_hidden("adminPanel", false);
        if let Some(btn) = by_id("adminButton") {
            let _ = btn.class_list().add_1("active");
        }
        self.render_import_result();
        if let Some(form) = by_id("movieForm") {
            let first = form.query_selector("input[name='title']").ok().flatten();
            focus_el(first.as_ref());
        }
    }

    fn close_admin(&self) {
        set_hidden("adminPanel", true);
        if let Some(btn) = by_id("adminButton") {
            let _ = btn.class_list().remove_1("active");
        }
        focus_id("adminButton");
    }

    fn add_movie_from_form(&self) {
        let Some(form) = form_el("movieForm") else { return };
        let Ok(fd) = FormData::new_with_form(&form) else { return };
        let get = |k: &str| fd.get(k).as_string().unwrap_or_default();

        let genres = split_list(&get("genres"));
        let episodes = parse_episodes_text(&get("episodes"));
        let seasons = vec![crate::models::Season {
            name: "Season 1".to_string(),
            episodes,
        }];
        let categories = infer_categories(&genres, &seasons);
        let year = get("year")
            .trim()
            .parse::<u32>()
            .unwrap_or_else(|_| current_year());
        let country = {
            let c = get("country");
            if c.trim().is_empty() {
                "Đang cập nhật".to_string()
            } else {
                c
            }
        };
        let status = {
            let s = get("status");
            if s.trim().is_empty() {
                "Hoàn thành".to_string()
            } else {
                s
            }
        };

        let raw_movie = json!({
            "title": get("title"),
            "originalTitle": get("originalTitle"),
            "thumbnail": get("thumbnail"),
            "banner": get("banner"),
            "description": get("description"),
            "genres": genres,
            "country": country,
            "year": year,
            "status": status,
            "category": categories,
            "seasons": seasons,
            "isNew": true
        });

        let validation = {
            let st = self.0.borrow();
            validate_movie_batch(std::slice::from_ref(&raw_movie), &st.movies)
        };
        if let Err(errors) = validation {
            set_text("importResult", &errors.join("\n"));
            return;
        }
        self.add_imported_movies(vec![raw_movie]);
        form.reset();
        self.show_toast("Đã thêm phim mới và hiển thị ngay.");
    }

    fn import_json_movies(&self) {
        let Some(ta) = textarea_el("jsonImportInput") else { return };
        let raw = ta.value().trim().to_string();
        if raw.is_empty() {
            set_text("importResult", "Hãy dán object hoặc array JSON trước.");
            return;
        }
        let parsed: Value = match serde_json::from_str(&raw) {
            Ok(v) => v,
            Err(err) => {
                set_text("importResult", &format!("JSON không hợp lệ: {err}"));
                return;
            }
        };
        let batch = match parsed {
            Value::Array(arr) => arr,
            other => vec![other],
        };
        let validation = {
            let st = self.0.borrow();
            validate_movie_batch(&batch, &st.movies)
        };
        if let Err(errors) = validation {
            set_text("importResult", &errors.join("\n"));
            return;
        }
        let count = batch.len();
        self.add_imported_movies(batch);
        ta.set_value("");
        set_text("importResult", &format!("Import thành công {count} phim."));
        self.show_toast("Đã import phim vào localStorage.");
    }

    fn add_imported_movies(&self, mut movies: Vec<Value>) {
        let now = now_ms();
        for item in &mut movies {
            if let Some(obj) = item.as_object_mut() {
                if !obj.contains_key("id") {
                    let title = obj
                        .get("title")
                        .and_then(|v| v.as_str())
                        .unwrap_or_default();
                    obj.insert("id".into(), json!(slugify(&repair_text(title))));
                }
                if !obj.contains_key("isNew") {
                    obj.insert("isNew".into(), json!(true));
                }
                obj.insert("updatedAt".into(), json!(now));
            }
        }
        {
            let mut st = self.0.borrow_mut();
            st.imported_raw.extend(movies);
            save_json(KEY_IMPORTED, &st.imported_raw);
        }
        self.rebuild_movie_list();
        self.render_filter_options();
        self.render_all();
        self.render_import_result();
    }

    fn export_imported_movies(&self) {
        let text = {
            let st = self.0.borrow();
            serde_json::to_string_pretty(&st.imported_raw).unwrap_or_default()
        };
        set_text(
            "importResult",
            if text.is_empty() {
                "Chưa có phim import."
            } else {
                &text
            },
        );
        if let Some(p) = write_clipboard(&text) {
            let app = self.clone();
            spawn_local(async move {
                if JsFuture::from(p).await.is_ok() {
                    app.show_toast("Đã copy JSON phim import.");
                } else {
                    app.show_toast("JSON đã hiển thị ở khung kết quả.");
                }
            });
        }
    }

    fn clear_imported_movies(&self) {
        if self.0.borrow().imported_raw.is_empty() {
            self.show_toast("Chưa có phim import để xóa.");
            return;
        }
        if !window()
            .confirm_with_message("Xóa toàn bộ phim đã import trên trình duyệt này?")
            .unwrap_or(false)
        {
            return;
        }
        {
            let mut st = self.0.borrow_mut();
            st.imported_raw.clear();
            save_json(KEY_IMPORTED, &st.imported_raw);
        }
        self.rebuild_movie_list();
        self.render_filter_options();
        self.render_all();
        self.render_import_result();
        self.show_toast("Đã xóa phim import.");
    }

    fn render_import_result(&self) {
        let count = self.0.borrow().imported_raw.len();
        set_text(
            "importResult",
            &if count > 0 {
                format!("Đang lưu local {count} phim import.")
            } else {
                "Chưa có phim import.".to_string()
            },
        );
    }

    fn open_history_panel(&self) {
        self.close_side_panels("history");
        set_hidden("historyPanel", false);
        if let Some(btn) = by_id("historyButton") {
            let _ = btn.class_list().add_1("active");
        }
        self.render_history_panel();
        let target = by_id("historyPanel")
            .and_then(|p| p.query_selector("[data-focusable]").ok().flatten())
            .or_else(|| by_id("closeHistoryButton"));
        focus_el(target.as_ref());
    }

    fn close_history_panel(&self) {
        set_hidden("historyPanel", true);
        if let Some(btn) = by_id("historyButton") {
            let _ = btn.class_list().remove_1("active");
        }
        focus_id("historyButton");
    }

    fn render_history_panel(&self) {
        let html = {
            let st = self.0.borrow();
            render_history_html(&st.history, &st.movies)
        };
        set_html("historyList", &html);
    }

    fn clear_all_history(&self) {
        {
            let mut st = self.0.borrow_mut();
            st.progress.clear();
            st.history.clear();
            save_json(KEY_PROGRESS, &st.progress);
            save_json(KEY_HISTORY, &st.history);
        }
        self.render_all();
        self.render_history_panel();
        if !is_hidden("detailView") && self.get_active_movie().is_some() {
            self.render_detail_episodes();
        }
        self.show_toast("Đã xóa toàn bộ lịch sử xem.");
    }

    fn remove_movie_history(&self, movie_id: &str) {
        let is_active = {
            let mut st = self.0.borrow_mut();
            st.progress.remove(movie_id);
            st.history.retain(|e| e.movie_id != movie_id);
            save_json(KEY_PROGRESS, &st.progress);
            save_json(KEY_HISTORY, &st.history);
            st.active_movie_id.as_deref() == Some(movie_id)
        };
        self.render_all();
        self.render_history_panel();
        if !is_hidden("detailView") && is_active {
            self.render_detail_episodes();
        }
    }

    fn play_random_movie(&self) {
        let filters = self.read_filters();
        let chosen = {
            let st = self.0.borrow();
            let smart_ids = st
                .active_smart_result
                .as_ref()
                .filter(|r| r.query == filters.query.trim())
                .map(|r| r.movie_ids.as_slice());
            let pool = get_filtered_movies(
                &st.movies,
                &st.active_category,
                &filters,
                smart_ids,
                &st.progress,
                &st.favorites,
                &st.history,
                &st.ratings,
            );
            let list: Vec<&Movie> = if pool.is_empty() {
                st.movies.iter().collect()
            } else {
                pool
            };
            if list.is_empty() {
                None
            } else {
                let idx = (Math::random() * (list.len() as f64)).floor() as usize;
                list.get(idx.min(list.len() - 1)).map(|m| m.id.clone())
            }
        };
        if let Some(id) = chosen {
            self.open_detail(&id, None, None, false, false, false);
        }
    }

    fn share_current_movie(&self) {
        let (title, desc, rel_url) = {
            let st = self.0.borrow();
            let Some(movie) = st
                .active_movie_id
                .as_ref()
                .and_then(|id| st.movies.iter().find(|m| &m.id == id))
            else {
                return;
            };
            let rel = build_movie_url(&movie.id, st.active_season_index, st.active_episode_index, false);
            (
                movie.title.clone(),
                if movie.description.is_empty() {
                    movie.title.clone()
                } else {
                    movie.description.clone()
                },
                rel,
            )
        };
        let href = window().location().href().unwrap_or_default();
        let abs_url = Url::new_with_base(&rel_url, &href)
            .map(|u| u.href())
            .unwrap_or(rel_url);

        if let Some(p) = try_native_share(&title, &desc, &abs_url) {
            spawn_local(async move {
                let _ = JsFuture::from(p).await;
            });
            return;
        }
        if let Some(p) = write_clipboard(&abs_url) {
            let app = self.clone();
            let fallback = abs_url.clone();
            spawn_local(async move {
                if JsFuture::from(p).await.is_ok() {
                    app.show_toast("Đã copy link phim.");
                } else {
                    app.show_toast(&fallback);
                }
            });
        } else {
            self.show_toast(&abs_url);
        }
    }

    fn add_history_entry(&self, movie_id: &str, episode_title: &str, watched: bool) {
        let mut st = self.0.borrow_mut();
        let s_idx = st.active_season_index;
        let e_idx = st.active_episode_index;
        let key = format!("{movie_id}:{s_idx}:{e_idx}");
        st.history.retain(|e| e.key != key);
        let cur_time = if !is_hidden("videoPlayer") && !is_hidden("playerView") {
            video_el("videoPlayer")
                .map(|v| v.current_time())
                .unwrap_or(0.0)
        } else {
            0.0
        };
        let now = now_ms();
        st.history.insert(
            0,
            HistoryEntry {
                key,
                movie_id: movie_id.to_string(),
                season_index: s_idx,
                episode_index: e_idx,
                episode_title: episode_title.to_string(),
                current_time: cur_time,
                watched,
                updated_at: now,
                watched_at: now,
            },
        );
        st.history.truncate(160);
        save_json(KEY_HISTORY, &st.history);
    }

    fn update_route_for_current(&self, is_playing: bool, push: bool) {
        let Some(url) = ({
            let st = self.0.borrow();
            st.active_movie_id.as_ref().map(|id| {
                build_movie_url(id, st.active_season_index, st.active_episode_index, is_playing)
            })
        }) else {
            return;
        };
        if let Ok(hist) = window().history() {
            if push {
                let _ = hist.push_state_with_url(&JsValue::NULL, "", Some(&url));
            } else {
                let _ = hist.replace_state_with_url(&JsValue::NULL, "", Some(&url));
            }
        }
    }

    fn replace_route(&self) {
        let pathname = window().location().pathname().unwrap_or_else(|_| "/".into());
        if let Ok(hist) = window().history() {
            let _ = hist.replace_state_with_url(&JsValue::NULL, "", Some(&pathname));
        }
    }

    fn apply_route_from_url(&self, should_push: bool) {
        let search = window().location().search().unwrap_or_default();
        let Ok(params) = UrlSearchParams::new_with_str(&search) else { return };

        if let Some(q) = params.get("q") {
            if let Some(inp) = input_el("searchInput") {
                if inp.value() != q {
                    inp.set_value(&q);
                    self.0.borrow_mut().active_smart_result = None;
                    self.render_home();
                }
            }
        }

        let Some(movie_id) = params.get("movie") else {
            set_hidden("finishedModal", true);
            if !is_hidden("playerView") {
                self.close_player(true);
            }
            if !is_hidden("detailView") {
                self.close_detail(true);
            }
            return;
        };

        let movie = {
            let st = self.0.borrow();
            st.movies.iter().find(|m| m.id == movie_id).cloned()
        };
        let Some(movie) = movie else { return };

        let raw_s = params
            .get("season")
            .and_then(|s| s.parse::<usize>().ok())
            .unwrap_or(0);
        let season_idx = clamp_index(raw_s, movie.seasons.len());
        let ep_count = movie
            .seasons
            .get(season_idx)
            .map(|s| s.episodes.len())
            .unwrap_or(1)
            .max(1);
        let raw_e = params
            .get("episode")
            .and_then(|s| s.parse::<usize>().ok())
            .unwrap_or(0);
        let episode_idx = clamp_index(raw_e, ep_count);
        let wants_play = params.get("play").as_deref() == Some("1");

        if !wants_play && !is_hidden("playerView") {
            self.close_player(true);
        }
        self.open_detail(
            &movie_id,
            Some(season_idx),
            Some(episode_idx),
            wants_play,
            !should_push,
            !should_push,
        );
    }

    fn update_seo(&self, movie: Option<&Movie>) {
        let href = window().location().href().unwrap_or_default();
        let origin = window().location().origin().unwrap_or_default();
        let pathname = window().location().pathname().unwrap_or_default();
        let page_url = format!("{origin}{pathname}");
        let default_img = Url::new_with_base("logo.svg", &href)
            .map(|u| u.href())
            .unwrap_or_else(|_| "logo.svg".to_string());

        let title = match movie {
            Some(m) => format!("{} - V Hub Cinema", m.title),
            None => "V Hub Cinema - Rạp phim tại nhà".to_string(),
        };
        let description: String = match movie {
            Some(m) => m.description.chars().take(155).collect(),
            None => "Web xem phim tĩnh tối ưu cho TV, AI gợi ý phim, lịch sử xem, yêu thích và import phim.".to_string(),
        };
        let image = match movie {
            Some(m) if !m.banner.is_empty() => m.banner.clone(),
            Some(m) => m.thumbnail.clone(),
            None => default_img,
        };

        document().set_title(&title);
        set_meta("name", "description", &description);
        set_meta("property", "og:title", &title);
        set_meta("property", "og:description", &description);
        set_meta("property", "og:image", &image);
        set_meta("name", "twitter:card", "summary_large_image");

        let json_ld = build_structured_data_json(movie, &page_url, &image, &description);
        set_text("structuredData", &json_ld);
    }

    fn is_remote_navigation_enabled(&self) -> bool {
        self.0.borrow().settings.remote_navigation || is_tv_device()
    }

    fn apply_remote_navigation_mode(&self) {
        let enabled = self.is_remote_navigation_enabled();
        if let Some(body) = document().body() {
            let _ = body.class_list().toggle_with_force("tv-remote-mode", enabled);
        }
        set_text(
            "remoteModeButton",
            if enabled {
                "Điều hướng bằng remote: Bật"
            } else {
                "Điều hướng bằng remote: Tắt"
            },
        );
        set_attr(
            "remoteModeButton",
            "aria-pressed",
            if enabled { "true" } else { "false" },
        );
    }

    fn toggle_theme(&self) {
        {
            let mut st = self.0.borrow_mut();
            st.settings.theme = if st.settings.theme == "amoled" {
                "netflix".to_string()
            } else {
                "amoled".to_string()
            };
            save_json(KEY_SETTINGS, &st.settings);
        }
        self.apply_theme();
    }

    fn apply_theme(&self) {
        let is_amoled = self.0.borrow().settings.theme == "amoled";
        if let Some(root) = document().document_element() {
            let _ = root.set_attribute("data-theme", if is_amoled { "amoled" } else { "netflix" });
        }
        set_text(
            "themeButton",
            if is_amoled {
                "Màu mặc định"
            } else {
                "Nền AMOLED"
            },
        );
    }

    fn handle_global_keys(&self, evt: Event) {
        let Ok(ke) = evt.dyn_into::<KeyboardEvent>() else { return };
        let key = normalize_remote_key(&ke);
        let should_handle = self
            .0
            .borrow_mut()
            .key_guard
            .should_handle(&ke.type_(), &key);
        if !should_handle || ke.alt_key() || ke.ctrl_key() || ke.meta_key() {
            return;
        }

        let remote_on = self.is_remote_navigation_enabled();
        if remote_on
            && matches!(
                key.as_str(),
                "ArrowUp" | "ArrowDown" | "ArrowLeft" | "ArrowRight"
            )
        {
            if let Some(body) = document().body() {
                let _ = body.class_list().add_1("tv-remote-mode");
            }
        }

        if !is_hidden("finishedModal") && matches!(key.as_str(), "Escape" | "Backspace") {
            ke.prevent_default();
            set_hidden("finishedModal", true);
            self.close_player(false);
            return;
        }

        if !is_hidden("playerView") {
            self.handle_player_keys(&ke, &key, remote_on);
            return;
        }

        let active = document().active_element();
        if is_typing_target(active.as_ref()) {
            if key == "Escape" {
                if let Some(el) = active.and_then(|e| e.dyn_into::<HtmlElement>().ok()) {
                    let _ = el.blur();
                }
            }
            return;
        }

        if matches!(key.as_str(), "Escape" | "Backspace") {
            ke.prevent_default();
            if let Some(menu) = details_el("headerMenu") {
                if menu.open() {
                    menu.set_open(false);
                    let sum = menu.query_selector("summary").ok().flatten();
                    focus_el(sum.as_ref());
                    return;
                }
            }
            if !is_hidden("assistantPanel") {
                self.close_assistant();
            } else if !is_hidden("adminPanel") {
                self.close_admin();
            } else if !is_hidden("historyPanel") {
                self.close_history_panel();
            } else if !is_hidden("detailView") {
                self.close_detail(false);
            }
            return;
        }

        if key.eq_ignore_ascii_case("r")
            && is_hidden("detailView")
            && is_hidden("assistantPanel")
            && is_hidden("adminPanel")
            && is_hidden("historyPanel")
            && is_hidden("finishedModal")
        {
            self.play_random_movie();
            return;
        }

        if matches!(
            key.as_str(),
            "ArrowUp" | "ArrowDown" | "ArrowLeft" | "ArrowRight"
        ) {
            if active.as_ref().map(|a| a.tag_name() == "SELECT").unwrap_or(false) {
                return;
            }
            if remote_on && !is_typing_target(active.as_ref()) {
                move_focus(&ke, &key);
            }
            return;
        }

        if remote_on && key == "Enter" {
            if let Some(el) = active {
                if el.tag_name() != "SELECT"
                    && el.matches("button, [data-focusable]").unwrap_or(false)
                {
                    ke.prevent_default();
                    if let Ok(html) = el.dyn_into::<HtmlElement>() {
                        html.click();
                    }
                }
            }
        }
    }

    fn handle_player_keys(&self, ke: &KeyboardEvent, key: &str, remote_on: bool) {
        self.show_player_controls(false);
        let active = document().active_element();
        let iframe_el = by_id("iframePlayer");
        let video_el_ref = by_id("videoPlayer");

        if matches!(
            key,
            "ArrowUp" | "ArrowDown" | "ArrowLeft" | "ArrowRight"
        ) {
            if active.as_ref().map(|a| a.tag_name() == "SELECT").unwrap_or(false) {
                return;
            }
            if remote_on && active.as_ref() != iframe_el.as_ref() {
                move_focus(ke, key);
            }
            return;
        }

        if remote_on && key == "Enter" {
            if let Some(el) = active.as_ref() {
                if el.tag_name() != "SELECT"
                    && el.matches("button, [data-focusable]").unwrap_or(false)
                    && Some(el) != video_el_ref.as_ref()
                    && Some(el) != iframe_el.as_ref()
                {
                    ke.prevent_default();
                    if let Ok(html) = el.clone().dyn_into::<HtmlElement>() {
                        html.click();
                    }
                    return;
                }
            }
        }

        if matches!(key, "Escape" | "Backspace") {
            ke.prevent_default();
            self.close_player(false);
            return;
        }
        if key.eq_ignore_ascii_case("n") {
            ke.prevent_default();
            self.play_next_episode();
            return;
        }
        if key.eq_ignore_ascii_case("p") {
            ke.prevent_default();
            self.play_previous_episode();
            return;
        }
        if key.eq_ignore_ascii_case("f") {
            ke.prevent_default();
            self.enter_landscape_playback(true);
            return;
        }
        if (key == " " || key == "MediaPlayPause" || key.eq_ignore_ascii_case("k"))
            && !is_hidden("videoPlayer")
            && !active
                .as_ref()
                .and_then(|a| a.matches("button, input, select, textarea, summary").ok())
                .unwrap_or(false)
        {
            ke.prevent_default();
            if let Some(video) = video_el("videoPlayer") {
                if video.paused() {
                    if let Ok(p) = video.play() {
                        spawn_local(async move {
                            let _ = JsFuture::from(p).await;
                        });
                    }
                } else {
                    let _ = video.pause();
                }
            }
        }
    }

    fn get_active_movie(&self) -> Option<Movie> {
        let st = self.0.borrow();
        st.active_movie_id
            .as_ref()
            .and_then(|id| st.movies.iter().find(|m| &m.id == id))
            .cloned()
    }

    fn get_stored_current_time_inner(
        &self,
        st: &AppState,
        movie_id: &str,
        season_index: usize,
        episode_index: usize,
    ) -> u64 {
        let Some(movie) = st.movies.iter().find(|m| m.id == movie_id) else {
            return 0;
        };
        if is_embed_url(get_episode_source(movie, season_index, episode_index)) {
            return 0;
        }
        let Some(prog) = st.progress.get(movie_id) else {
            return 0;
        };
        let key = episode_key(season_index, episode_index);
        if prog.watched.get(&key).copied().unwrap_or(false) {
            return 0;
        }
        get_saved_episode_position(prog, season_index, episode_index)
            .map(|p| p.current_time)
            .unwrap_or(0)
    }

    fn show_toast(&self, message: &str) {
        if let Some(id) = self.0.borrow_mut().toast_timer.take() {
            window().clear_timeout_with_handle(id);
        }
        set_text("toast", message);
        set_hidden("toast", false);
        let app = self.clone();
        let cb = Closure::once(move || {
            app.0.borrow_mut().toast_timer = None;
            set_hidden("toast", true);
        });
        if let Ok(id) = window().set_timeout_with_callback_and_timeout_and_arguments_0(
            cb.as_ref().unchecked_ref::<Function>(),
            2800,
        ) {
            self.0.borrow_mut().toast_timer = Some(id);
        }
        cb.forget();
    }
}

fn closest_from_event(evt: &Event, selector: &str) -> Option<Element> {
    let target = evt.target()?;
    let el = target.dyn_into::<Element>().ok()?;
    el.closest(selector).ok().flatten()
}

fn fill_select(id: &str, all_label: &str, values: &[String]) {
    let Some(sel) = select_el(id) else { return };
    let prev = sel.value();
    let mut html = format!("<option value=\"all\">{}</option>", escape_html(all_label));
    for v in values {
        html.push_str(&format!(
            "<option value=\"{}\">{}</option>",
            escape_attr(v),
            escape_html(v)
        ));
    }
    sel.set_inner_html(&html);
    if values.iter().any(|v| v == &prev) {
        sel.set_value(&prev);
    } else {
        sel.set_value("all");
    }
}

fn get_saved_selection(movie: &Movie, progress: Option<&MovieProgress>) -> (usize, usize) {
    let Some(p) = progress else { return (0, 0) };
    if let Some(season) = movie.seasons.get(p.season_index) {
        if p.episode_index < season.episodes.len() {
            return (p.season_index, p.episode_index);
        }
    }
    (0, 0)
}

fn clamp_index(index: usize, len: usize) -> usize {
    if len == 0 {
        0
    } else {
        index.min(len - 1)
    }
}

fn get_finite_video_duration() -> f64 {
    let d = video_el("videoPlayer").map(|v| v.duration()).unwrap_or(f64::NAN);
    if d.is_finite() && d > 0.0 { d } else { 0.0 }
}

fn controls_have_focus() -> bool {
    let Some(frame) = by_id("playerFrame") else { return false };
    let Some(ctrl) = frame.query_selector(".player-controls").ok().flatten() else {
        return false;
    };
    let active = document().active_element();
    ctrl.contains(active.as_deref().map(|e| e.as_ref()))
}

fn should_auto_hide_controls() -> bool {
    if is_hidden("playerView") {
        return false;
    }
    if is_hidden("videoPlayer") {
        return true;
    }
    video_el("videoPlayer")
        .map(|v| !v.paused() && !v.ended())
        .unwrap_or(false)
}

fn update_ep_progress_dom(
    root_id: &str,
    selector: &str,
    pct: u8,
    status: &str,
    season_name: &str,
) {
    if is_hidden(root_id) {
        return;
    }
    let Some(root) = by_id(root_id) else { return };
    let Some(btn) = root.query_selector(selector).ok().flatten() else { return };
    if let Some(bar) = btn
        .query_selector(".episode-progress")
        .ok()
        .flatten()
        .and_then(|e| e.dyn_into::<HtmlElement>().ok())
    {
        bar.set_hidden(pct == 0);
        if let Some(fill) = bar
            .query_selector("i")
            .ok()
            .flatten()
            .and_then(|e| e.dyn_into::<HtmlElement>().ok())
        {
            let _ = fill.style().set_property("width", &format!("{pct}%"));
        }
    }
    if let Some(label) = btn
        .query_selector(".episode-status-label, .watch-episode-status")
        .ok()
        .flatten()
    {
        if label.class_list().contains("watch-episode-status") {
            let text = if season_name.is_empty() {
                status.to_string()
            } else {
                format!("{season_name} · {status}")
            };
            label.set_text_content(Some(&text));
        } else {
            label.set_text_content(Some(status));
        }
    }
}

fn build_movie_url(movie_id: &str, season_index: usize, episode_index: usize, play: bool) -> String {
    let href = window().location().href().unwrap_or_else(|_| "https://ving1009.github.io/".into());
    let Ok(url) = Url::new(&href) else {
        return format!("?movie={movie_id}&season={season_index}&episode={episode_index}");
    };
    let params = url.search_params();
    params.set("movie", movie_id);
    params.set("season", &season_index.to_string());
    params.set("episode", &episode_index.to_string());
    if play {
        params.set("play", "1");
    } else {
        params.delete("play");
    }
    let query = params.to_string().as_string().unwrap_or_default();
    let pathname = url.pathname();
    let hash = url.hash();
    if query.is_empty() {
        format!("{pathname}{hash}")
    } else {
        format!("{pathname}?{query}{hash}")
    }
}

fn set_meta(attr: &str, name: &str, content: &str) {
    let sel = format!("meta[{attr}=\"{name}\"]");
    if let Some(tag) = document().query_selector(&sel).ok().flatten() {
        let _ = tag.set_attribute("content", content);
    }
}

fn load_hls_library<F, E>(on_load: F, on_error: E)
where
    F: FnOnce() + 'static,
    E: FnOnce() + 'static,
{
    if hls_is_supported() {
        on_load();
        return;
    }
    let Ok(script_el) = document().create_element("script") else {
        on_error();
        return;
    };
    let Ok(script) = script_el.dyn_into::<HtmlScriptElement>() else {
        on_error();
        return;
    };
    script.set_src("https://cdn.jsdelivr.net/npm/hls.js@1.5.20/dist/hls.min.js");
    script.set_async(true);

    let load_cb = Closure::once(on_load);
    let err_cb = Closure::once(on_error);
    script.set_onload(Some(load_cb.as_ref().unchecked_ref()));
    script.set_onerror(Some(err_cb.as_ref().unchecked_ref()));
    load_cb.forget();
    err_cb.forget();

    if let Some(head) = document().head() {
        let _ = head.append_child(&script);
    }
}
