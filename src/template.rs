use crate::icons;

pub fn build_app_template() -> String {
    format!(
        r##"
  <div class="app-shell" id="appShell">
    <header class="site-header" id="siteHeader">
      <div class="header-inner">
        <button class="brand" id="homeButton" type="button" data-focusable aria-label="V Hub Cinema — Về trang chủ">
          <img class="brand-symbol" src="logo.png?v=20261230-0150" alt="" width="40" height="40">
          <span class="brand-text">
            <strong>V HUB</strong>
            <small>CINEMA</small>
          </span>
        </button>

        <nav class="nav-list" id="navList" aria-label="Danh mục phim"></nav>

        <div class="header-tools">
          <form class="search-bar" id="searchForm" role="search">
            <label class="sr-only" for="searchInput">Tìm kiếm phim theo tên, thể loại, phần</label>
            <span class="search-icon">{search_icon}</span>
            <input id="searchInput" type="search" placeholder="Tìm phim..." autocomplete="off" data-focusable>
            <button class="search-clear" id="searchClearButton" type="button" hidden aria-label="Xóa từ khóa tìm kiếm" data-focusable>{close_icon}</button>
          </form>

          <details class="header-menu" id="headerMenu">
            <summary class="header-menu-button" data-focusable aria-label="Mở menu tiện ích">
              {menu_icon}
              <span>Tiện ích</span>
            </summary>
            <div class="header-menu-panel" role="group" aria-label="Các tiện ích">
              <button class="menu-item" id="historyButton" type="button" data-focusable>{history_icon}<span>Lịch sử xem</span></button>
              <button class="menu-item" id="randomButton" type="button" data-focusable>{shuffle_icon}<span>Chọn phim ngẫu nhiên</span></button>
              <button class="menu-item" id="adminButton" type="button" data-focusable>{plus_icon}<span>Thêm phim mới</span></button>
              <div class="menu-divider" role="separator"></div>
              <button class="menu-item" id="themeButton" type="button" data-focusable>{moon_icon}<span id="themeButtonLabel">Nền đen OLED</span></button>
              <button class="menu-item" id="remoteModeButton" type="button" data-focusable aria-pressed="false">{tv_icon}<span id="remoteModeLabel">Remote TV: Tắt</span></button>
            </div>
          </details>
        </div>
      </div>
    </header>

    <main class="main-stage" id="mainStage">
      <section class="hero" id="heroSection" aria-label="Phim nổi bật"></section>

      <div class="stage-content">
        <section class="shelf" id="continueShelf" hidden>
          <div class="section-heading">
            <div>
              <p class="eyebrow">XEM TIẾP</p>
              <h2>Tiếp tục xem</h2>
            </div>
            <div class="section-actions">
              <button class="ghost-button compact" id="clearHistoryButton" type="button" data-focusable>{trash_icon}<span>Xóa lịch sử</span></button>
            </div>
          </div>
          <div class="movie-row continue-row" id="continueRow"></div>
        </section>

        <section class="shelf" id="recommendedShelf">
          <div class="section-heading">
            <div>
              <p class="eyebrow">TUYỂN CHỌN</p>
              <h2>Đề xuất cho bạn</h2>
            </div>
          </div>
          <div class="movie-row" id="recommendedRow"></div>
        </section>

        <section class="shelf collection-shelf" id="seriesShelf" hidden>
          <div class="section-heading">
            <div>
              <p class="eyebrow">NHIỀU TẬP</p>
              <h2>Phim bộ nổi bật</h2>
            </div>
            <div class="section-actions">
              <button class="shelf-more" type="button" data-show-category="series" data-focusable><span>Xem tất cả</span>{chev_right}</button>
            </div>
          </div>
          <div class="movie-row" id="seriesRow"></div>
        </section>

        <section class="shelf collection-shelf" id="animationShelf" hidden>
          <div class="section-heading">
            <div>
              <p class="eyebrow">ANIME &amp; HOẠT HÌNH</p>
              <h2>Hoạt hình chọn lọc</h2>
            </div>
            <div class="section-actions">
              <button class="shelf-more" type="button" data-show-category="animation" data-focusable><span>Xem tất cả</span>{chev_right}</button>
            </div>
          </div>
          <div class="movie-row" id="animationRow"></div>
        </section>

        <section class="shelf collection-shelf" id="movieShelf" hidden>
          <div class="section-heading">
            <div>
              <p class="eyebrow">ĐIỆN ẢNH</p>
              <h2>Phim lẻ đặc sắc</h2>
            </div>
            <div class="section-actions">
              <button class="shelf-more" type="button" data-show-category="movie" data-focusable><span>Xem tất cả</span>{chev_right}</button>
            </div>
          </div>
          <div class="movie-row" id="movieRow"></div>
        </section>

        <section class="shelf library-shelf" id="libraryShelf">
          <div class="library-header">
            <div class="library-title-group">
              <p class="eyebrow" id="gridEyebrow">THƯ VIỆN</p>
              <div class="library-title-row">
                <h1 id="pageTitle">Tất cả phim</h1>
                <span class="result-pill" id="resultCount"></span>
              </div>
            </div>

            <div class="library-controls">
              <button class="ghost-button compact" id="resetFiltersButton" type="button" hidden data-focusable>{close_icon}<span>Đặt lại lọc</span></button>
            </div>
          </div>

          <details class="filters-shell" id="filtersShell">
            <summary class="filters-toggle" data-focusable>
              <span class="filters-toggle-main">{sliders_icon}<span>Bộ lọc &amp; Sắp xếp</span><span class="filter-active-badge" id="activeFilterBadge" hidden>0</span></span>
              <span class="filters-toggle-hint">Thể loại · Năm · Quốc gia · Số tập</span>
            </summary>
            <div class="filter-bar" role="group" aria-label="Bộ lọc phim">
              <label class="filter-field">
                <span>Thể loại</span>
                <select id="genreFilter" data-focusable></select>
              </label>
              <label class="filter-field">
                <span>Năm</span>
                <select id="yearFilter" data-focusable></select>
              </label>
              <label class="filter-field">
                <span>Quốc gia</span>
                <select id="countryFilter" data-focusable></select>
              </label>
              <label class="filter-field">
                <span>Trạng thái</span>
                <select id="statusFilter" data-focusable></select>
              </label>
              <label class="filter-field">
                <span>Số tập</span>
                <select id="episodeFilter" data-focusable>
                  <option value="all">Tất cả</option>
                  <option value="single">Phim lẻ</option>
                  <option value="short">1–12 tập</option>
                  <option value="medium">13–30 tập</option>
                  <option value="long">Trên 30 tập</option>
                </select>
              </label>
              <label class="filter-field">
                <span>Sắp xếp</span>
                <select id="sortFilter" data-focusable>
                  <option value="smart">Mặc định</option>
                  <option value="trending">Nổi bật nhất</option>
                  <option value="recent">Mới cập nhật</option>
                  <option value="year-desc">Năm mới nhất</option>
                  <option value="title-asc">Tên A–Z</option>
                  <option value="rating-desc">Điểm cao nhất</option>
                  <option value="episodes-desc">Nhiều tập nhất</option>
                </select>
              </label>
            </div>
          </details>

          <div class="movie-grid" id="movieGrid" aria-live="polite"></div>
        </section>
      </div>
    </main>

    <nav class="mobile-tabbar" id="mobileTabbar" aria-label="Điều hướng nhanh">
      <button type="button" id="mobileHomeButton" data-focusable aria-label="Trang chủ">{home_icon}<small>Trang chủ</small></button>
      <button type="button" id="mobileSeriesButton" data-focusable aria-label="Phim bộ">{layers_icon}<small>Phim bộ</small></button>
      <button type="button" id="mobileContinueButton" data-focusable aria-label="Đang xem">{play_icon}<small>Đang xem</small></button>
      <button type="button" id="mobileFavoritesButton" data-focusable aria-label="Yêu thích">{heart_icon}<small>Yêu thích</small></button>
    </nav>
  </div>

  <section class="detail-view" id="detailView" hidden aria-modal="true" role="dialog" aria-labelledby="detailTitle">
    <div class="detail-backdrop" id="detailBackdrop"></div>
    <article class="detail-panel">
      <button class="icon-button close-button" id="closeDetailButton" type="button" aria-label="Đóng chi tiết phim" data-focusable>{close_icon}</button>
      <div class="detail-poster-wrap">
        <img class="detail-poster" id="detailPoster" alt="">
      </div>
      <div class="detail-info">
        <p class="eyebrow" id="detailCategory"></p>
        <h2 id="detailTitle"></h2>
        <p class="original-title" id="detailOriginalTitle"></p>
        <p class="detail-desc" id="detailDescription"></p>
        <div class="detail-meta" id="detailMeta"></div>
        <div class="detail-actions">
          <button class="primary-button" id="playButton" type="button" data-focusable>{play_icon}<span id="playButtonLabel">Xem ngay</span></button>
          <button class="secondary-button" id="favoriteButton" type="button" data-focusable aria-pressed="false">{heart_icon}<span>Yêu thích</span></button>
          <button class="secondary-button" id="shareButton" type="button" data-focusable>{share_icon}<span>Chia sẻ</span></button>
          <button class="ghost-button" id="clearMovieProgressButton" type="button" data-focusable>{trash_icon}<span>Xóa tiến trình</span></button>
        </div>

        <div class="rating-box" id="ratingBox" aria-label="Đánh giá phim"></div>

        <section class="season-picker" aria-labelledby="seasonPickerTitle">
          <div class="season-picker-header">
            <div>
              <p class="eyebrow">CHỌN PHIÊN BẢN</p>
              <h3 id="seasonPickerTitle">Các phần phim</h3>
            </div>
            <span id="seasonCount" class="season-count"></span>
          </div>
          <label class="season-quick" id="seasonQuickWrap" for="seasonQuickSelect">
            <span>Chọn nhanh phần / bản phát</span>
            <select id="seasonQuickSelect" aria-label="Chọn phần phim và ngôn ngữ" data-focusable></select>
          </label>
          <div class="season-tabs" id="seasonTabs" role="group" aria-label="Các phần phim và bản phát"></div>
          <p class="season-selected-info" id="seasonSelectedInfo" aria-live="polite"></p>
        </section>

        <section class="episode-section" aria-labelledby="episodeSectionTitle">
          <div class="episode-section-header">
            <div>
              <p class="eyebrow">CHỌN TẬP</p>
              <h3 id="episodeSectionTitle">Danh sách tập</h3>
            </div>
            <form class="episode-jump" id="episodeJumpForm" autocomplete="off">
              <label for="episodeJumpInput">Đến tập</label>
              <input id="episodeJumpInput" type="number" min="1" step="1" placeholder="Số tập" inputmode="numeric" data-focusable>
              <button class="secondary-button compact" type="submit" data-focusable>Đi đến</button>
            </form>
          </div>
          <div class="episode-pages" id="detailEpisodePages">
            <button class="ghost-button compact" id="detailPagePrev" type="button" data-focusable>{chev_left}<span>48 tập trước</span></button>
            <label class="episode-page-label">Nhóm tập <select id="detailPageSelect" aria-label="Chọn nhóm tập" data-focusable></select></label>
            <span class="episode-range" id="detailEpisodeRange" aria-live="polite"></span>
            <button class="ghost-button compact" id="detailPageNext" type="button" data-focusable><span>48 tập sau</span>{chev_right}</button>
          </div>
          <div class="episode-grid" id="episodeGrid"></div>
        </section>

        <section class="comments-panel">
          <div class="section-heading compact-heading">
            <h3>Ghi chú &amp; Bình luận</h3>
            <span class="section-note">Lưu cục bộ trên trình duyệt này</span>
          </div>
          <form class="comment-form" id="commentForm">
            <label class="sr-only" for="commentInput">Viết cảm nhận của bạn</label>
            <input id="commentInput" type="text" placeholder="Viết cảm nhận hoặc ghi chú về bộ phim..." data-focusable>
            <button class="primary-button compact" type="submit" data-focusable>Gửi</button>
          </form>
          <div class="comment-list" id="commentList"></div>
        </section>

        <section class="related-panel">
          <div class="section-heading compact-heading">
            <h3>Phim tương tự</h3>
          </div>
          <div class="movie-row mini-row" id="relatedRow"></div>
        </section>
      </div>
    </article>
  </section>

  <section class="player-view" id="playerView" hidden role="dialog" aria-modal="true" aria-label="Trình phát phim">
    <div class="player-page">
      <div class="watch-column">
        <div class="clean-player-frame" id="playerFrame">
          <video id="videoPlayer" controls playsinline preload="metadata"></video>
          <iframe id="iframePlayer" title="Trình phát nhúng" allow="autoplay; fullscreen; picture-in-picture; encrypted-media" allowfullscreen hidden></iframe>
          <div class="player-controls" aria-label="Điều khiển trình phát">
            <button class="player-control-button" id="playerCloseButton" type="button" aria-label="Thoát trình phát" data-focusable>{arrow_left}<span>Quay lại</span></button>
            <button class="player-control-button" id="playerEmbedButton" type="button" aria-label="Chuyển remote vào trình phát nhúng" data-focusable hidden>{tv_icon}<span>Điều khiển video</span></button>
            <button class="player-control-button" id="playerFullscreenButton" type="button" aria-label="Toàn màn hình" data-focusable>{max_icon}<span>Toàn màn hình</span></button>
          </div>
        </div>

        <section class="watch-info" aria-label="Thông tin phim đang xem">
          <p class="eyebrow" id="playerKicker">V HUB · ĐANG PHÁT</p>
          <h2 id="playerTitle"></h2>
          <p class="watch-meta" id="playerMeta"></p>

          <section class="playback-progress" aria-label="Tiến độ xem tập phim">
            <div class="playback-progress-top">
              <strong id="playerProgressStatus">Chưa có thời gian phát</strong>
              <span id="playerProgressClock" aria-live="off">--:-- / --:--</span>
            </div>
            <div class="playback-progress-track" id="playerProgressTrack" role="progressbar" aria-label="Phần trăm tập đã xem" aria-valuemin="0" aria-valuemax="100" aria-valuenow="0">
              <span id="playerProgressFill"></span>
            </div>
            <small id="playerProgressHint">Tiến độ từng tập lưu trên trình duyệt đang dùng.</small>
          </section>

          <div class="watch-channel">
            <img class="watch-channel-avatar" id="playerChannelPoster" src="logo.png?v=20261230-0150" alt="" width="48" height="48" loading="lazy">
            <div class="watch-channel-copy">
              <strong>V Hub Cinema</strong>
              <span id="playerChannelSubtitle">Chọn phần và tập trong danh sách bên cạnh</span>
            </div>
            <div class="watch-channel-actions">
              <button class="watch-pill" id="playerFavoriteButton" type="button" data-focusable aria-pressed="false">{heart_icon}<span>Lưu phim</span></button>
              <button class="watch-pill" id="playerShareButton" type="button" data-focusable>{share_icon}<span>Chia sẻ</span></button>
            </div>
          </div>

          <div class="watch-actions">
            <button class="secondary-button compact" id="playerPrevButton" type="button" data-focusable>{chev_left}<span>Tập trước</span></button>
            <button class="secondary-button compact" id="playerNextButton" type="button" data-focusable><span>Tập tiếp</span>{chev_right}</button>
            <button class="ghost-button compact" id="playerDetailButton" type="button" data-focusable>{info_icon}<span>Chi tiết phim</span></button>
            <button class="ghost-button compact episode-toggle" id="playerEpisodeToggle" type="button" aria-controls="watchSidebar" aria-expanded="false" data-focusable>{list_icon}<span>Danh sách tập</span></button>
            <button class="ghost-button compact mark-done-btn" id="playerMarkDoneButton" type="button" hidden data-focusable>{check_icon}<span>Đã xem xong tập này</span></button>
          </div>
        </section>

        <div class="auto-next-banner" id="autoNextBanner" hidden aria-live="polite" role="status">
          <div class="auto-next-copy">
            <strong id="autoNextTitle">Tập tiếp theo</strong>
            <span id="autoNextCountdown">Tự chuyển sau 5 giây</span>
          </div>
          <button class="primary-button compact" id="autoNextPlayButton" type="button" data-focusable>{play_icon}<span>Phát ngay</span></button>
          <button class="ghost-button compact" id="autoNextCancelButton" type="button" data-focusable>Hủy</button>
        </div>
      </div>

      <aside class="watch-sidebar" id="watchSidebar" aria-label="Danh sách tập">
        <div class="section-heading compact-heading">
          <h3>Các tập phim</h3>
          <span class="section-note" id="playerEpisodeCount"></span>
        </div>
        <label class="player-season-label">
          <span>Chọn phần</span>
          <select id="playerSeasonSelect" aria-label="Chọn phần của phim" data-focusable></select>
        </label>
        <div class="episode-pages player-episode-pages" id="playerEpisodePages">
          <button class="ghost-button compact" id="playerPagePrev" type="button" aria-label="Trang tập trước" data-focusable>{chev_left}<span>Trước</span></button>
          <label class="episode-page-label player-page-label"><span>Nhóm</span><select id="playerPageSelect" aria-label="Chọn nhóm tập trong trình phát" data-focusable></select></label>
          <span class="episode-range" id="playerEpisodeRange" aria-live="polite"></span>
          <button class="ghost-button compact" id="playerPageNext" type="button" aria-label="Trang tập sau" data-focusable><span>Sau</span>{chev_right}</button>
        </div>
        <div class="watch-episode-list" id="playerEpisodeList"></div>
      </aside>
    </div>
  </section>

  <aside class="drawer-panel admin-panel" id="adminPanel" hidden aria-label="Quản lý phim">
    <div class="panel-header">
      <div>
        <p class="eyebrow">QUẢN LÝ THƯ VIỆN</p>
        <h2>Thêm phim mới</h2>
      </div>
      <button class="icon-button" id="closeAdminButton" type="button" aria-label="Đóng quản lý phim" data-focusable>{close_icon}</button>
    </div>

    <form class="movie-form" id="movieForm">
      <div class="form-grid">
        <label class="field"><span>Tên phim</span><input name="title" required data-focusable></label>
        <label class="field"><span>Tên gốc</span><input name="originalTitle" data-focusable></label>
        <label class="field"><span>Link poster</span><input name="thumbnail" type="url" required data-focusable></label>
        <label class="field"><span>Link banner</span><input name="banner" type="url" data-focusable></label>
        <label class="field"><span>Thể loại</span><input name="genres" placeholder="Hoạt Hình, Phiêu Lưu" required data-focusable></label>
        <label class="field"><span>Quốc gia</span><input name="country" placeholder="Nhật Bản" data-focusable></label>
        <label class="field"><span>Năm phát hành</span><input name="year" type="number" min="1900" max="2100" data-focusable></label>
        <label class="field"><span>Trạng thái</span><input name="status" placeholder="Hoàn thành / Đang chiếu" data-focusable></label>
      </div>
      <label class="field"><span>Mô tả</span><textarea name="description" rows="4" required data-focusable></textarea></label>
      <label class="field"><span>Danh sách tập và link nhúng</span><textarea name="episodes" rows="7" placeholder="Tập 1: https://...&#10;Tập 2: https://..." required data-focusable></textarea></label>
      <div class="form-actions">
        <button class="primary-button" type="submit" data-focusable>{plus_icon}<span>Thêm vào web</span></button>
        <button class="secondary-button" id="exportMoviesButton" type="button" data-focusable>Xuất JSON</button>
        <button class="ghost-button" id="clearImportedButton" type="button" data-focusable>Xóa phim đã import</button>
      </div>
    </form>

    <div class="import-box">
      <div class="section-heading compact-heading">
        <h3>Import nhanh JSON</h3>
        <span class="section-note">Dán object hoặc array phim</span>
      </div>
      <label class="sr-only" for="jsonImportInput">Dữ liệu JSON phim</label>
      <textarea id="jsonImportInput" rows="8" placeholder='[{{ "title": "...", "thumbnail": "...", "seasons": [...] }}]' data-focusable></textarea>
      <button class="secondary-button" id="importJsonButton" type="button" data-focusable>Kiểm tra &amp; Import</button>
      <pre id="importResult" aria-live="polite"></pre>
    </div>
  </aside>

  <aside class="drawer-panel history-panel" id="historyPanel" hidden aria-label="Lịch sử xem">
    <div class="panel-header">
      <div>
        <p class="eyebrow">NHẬT KÝ XEM</p>
        <h2>Lịch sử xem</h2>
      </div>
      <button class="icon-button" id="closeHistoryButton" type="button" aria-label="Đóng lịch sử xem" data-focusable>{close_icon}</button>
    </div>
    <div class="history-list" id="historyList"></div>
  </aside>

  <div class="modal" id="finishedModal" hidden role="dialog" aria-modal="true" aria-labelledby="finishedTitle">
    <div class="modal-card">
      <p class="eyebrow">HOÀN THÀNH</p>
      <h2 id="finishedTitle">Bạn đã xem xong bộ phim này.</h2>
      <p class="modal-copy">Bạn muốn xem lại từ đầu hay khám phá các bộ phim nổi bật khác?</p>
      <div class="modal-actions">
        <button class="primary-button" id="replayButton" type="button" data-focusable>{play_icon}<span>Xem lại từ đầu</span></button>
        <button class="secondary-button" id="showRecommendationsButton" type="button" data-focusable>Phim nổi bật</button>
        <button class="ghost-button" id="closeFinishedButton" type="button" data-focusable>Đóng</button>
      </div>
    </div>
  </div>

  <div class="toast" id="toast" hidden role="status" aria-live="polite"></div>
"##,
        search_icon = icons::SEARCH,
        close_icon = icons::CLOSE,
        menu_icon = icons::MENU,
        history_icon = icons::HISTORY,
        shuffle_icon = icons::SHUFFLE,
        plus_icon = icons::PLUS,
        moon_icon = icons::MOON,
        tv_icon = icons::TV,
        trash_icon = icons::TRASH,
        chev_left = icons::CHEVRON_LEFT,
        chev_right = icons::CHEVRON_RIGHT,
        sliders_icon = icons::SLIDERS,
        home_icon = icons::HOME,
        layers_icon = icons::LAYERS,
        play_icon = icons::PLAY_SOLID,
        heart_icon = icons::HEART,
        share_icon = icons::SHARE,
        arrow_left = icons::ARROW_LEFT,
        max_icon = icons::MAXIMIZE,
        info_icon = icons::INFO,
        list_icon = icons::LIST,
        check_icon = icons::CHECK,
    )
}
