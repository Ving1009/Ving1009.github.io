pub const APP_TEMPLATE: &str = r##"
  <div class="app-shell" id="appShell">
    <aside class="side-rail" aria-label="Điều hướng chính">
      <button class="brand" id="homeButton" type="button" data-focusable>
        <img class="brand-symbol" src="logo.svg" alt="" width="55" height="55">
        <span>
          <strong>V HUB</strong>
          <small>CINEMA · RUST</small>
        </span>
      </button>

      <nav class="nav-list" id="navList" aria-label="Danh mục phim"></nav>

      <div class="rail-actions">
        <button class="rail-button assistant-shortcut" id="assistantButton" type="button" data-focusable>✧ Gợi ý AI</button>
        <details class="header-menu" id="headerMenu">
          <summary class="header-menu-button" data-focusable aria-label="Mở menu tiện ích">☰ <span>Tiện ích</span></summary>
          <div class="header-menu-panel" role="group" aria-label="Các tiện ích khác">
            <button class="rail-button" id="historyButton" type="button" data-focusable>◷ Lịch sử xem</button>
            <button class="rail-button" id="randomButton" type="button" data-focusable>↻ Chọn phim ngẫu nhiên</button>
            <button class="rail-button" id="adminButton" type="button" data-focusable>＋ Thêm phim</button>
            <button class="rail-button" id="themeButton" type="button" data-focusable>Nền AMOLED</button>
            <button class="rail-button" id="remoteModeButton" type="button" data-focusable aria-pressed="false">Điều hướng bằng remote: Tắt</button>
          </div>
        </details>
      </div>
    </aside>

    <main class="main-stage">
      <header class="topbar">
        <div>
          <p class="eyebrow">V HUB / THƯ VIỆN PHIM</p>
          <h1 id="pageTitle">Khám phá phim</h1>
        </div>

        <form class="search-console" id="searchForm" role="search">
          <label class="sr-only" for="searchInput">Tìm kiếm phim</label>
          <input id="searchInput" type="search" placeholder="Tìm tên phim, thể loại, nội dung..." autocomplete="off" data-focusable>
          <button class="primary-button compact" id="smartSearchButton" type="submit" data-focusable>Tìm AI</button>
        </form>
      </header>

      <section class="hero" id="heroSection" aria-label="Phim nổi bật"></section>
      <p class="hero-hint">Chọn phim yêu thích · Xem tiếp trên mọi thiết bị sử dụng cùng trình duyệt</p>

      <details class="filters-shell" id="filtersShell"><summary class="filters-toggle" data-focusable>Bộ lọc nâng cao <span>Thể loại · Năm · Sắp xếp</span></summary>
      <section class="filter-bar" aria-label="Bộ lọc nâng cao">
        <label>
          <span>Thể loại</span>
          <select id="genreFilter" data-focusable></select>
        </label>
        <label>
          <span>Năm</span>
          <select id="yearFilter" data-focusable></select>
        </label>
        <label>
          <span>Quốc gia</span>
          <select id="countryFilter" data-focusable></select>
        </label>
        <label>
          <span>Trạng thái</span>
          <select id="statusFilter" data-focusable></select>
        </label>
        <label>
          <span>Số tập</span>
          <select id="episodeFilter" data-focusable>
            <option value="all">Tất cả</option>
            <option value="single">Phim lẻ</option>
            <option value="short">1-12 tập</option>
            <option value="medium">13-30 tập</option>
            <option value="long">Trên 30 tập</option>
          </select>
        </label>
        <label>
          <span>Sắp xếp</span>
          <select id="sortFilter" data-focusable>
            <option value="smart">Thông minh</option>
            <option value="trending">Top trending</option>
            <option value="recent">Mới cập nhật</option>
            <option value="year-desc">Năm mới nhất</option>
            <option value="title-asc">Tên A-Z</option>
            <option value="rating-desc">Điểm cao</option>
            <option value="episodes-desc">Nhiều tập</option>
          </select>
        </label>
      </section>
      </details>

      <section class="shelf" id="continueShelf" hidden>
        <div class="section-heading">
          <div>
            <p class="eyebrow">Xem tiếp</p>
            <h2>Tiếp tục xem</h2>
          </div>
          <button class="ghost-button" id="clearHistoryButton" type="button" data-focusable>Xóa lịch sử</button>
        </div>
        <div class="movie-row" id="continueRow"></div>
      </section>

      <section class="shelf" id="recommendedShelf">
        <div class="section-heading">
          <div>
            <p class="eyebrow">Dành cho bạn</p>
            <h2>Dành riêng cho bạn</h2>
          </div>
        </div>
        <div class="movie-row" id="recommendedRow"></div>
      </section>

      <section class="shelf collection-shelf" id="seriesShelf" hidden>
        <div class="section-heading">
          <div><p class="eyebrow">KHÁM PHÁ</p><h2>Phim bộ nổi bật</h2></div>
          <button class="shelf-more" type="button" data-show-category="series" data-focusable>Xem tất cả <span aria-hidden="true">›</span></button>
        </div>
        <div class="movie-row" id="seriesRow"></div>
      </section>
      <section class="shelf collection-shelf" id="animationShelf" hidden>
        <div class="section-heading">
          <div><p class="eyebrow">CHỌN LỌC</p><h2>Hoạt hình &amp; Anime</h2></div>
          <button class="shelf-more" type="button" data-show-category="animation" data-focusable>Xem tất cả <span aria-hidden="true">›</span></button>
        </div>
        <div class="movie-row" id="animationRow"></div>
      </section>
      <section class="shelf collection-shelf" id="movieShelf" hidden>
        <div class="section-heading">
          <div><p class="eyebrow">PHIM HAY</p><h2>Phim lẻ &amp; Điện ảnh</h2></div>
          <button class="shelf-more" type="button" data-show-category="movie" data-focusable>Xem tất cả <span aria-hidden="true">›</span></button>
        </div>
        <div class="movie-row" id="movieRow"></div>
      </section>

      <section class="shelf library-shelf">
        <div class="section-heading">
          <div>
            <p class="eyebrow" id="gridEyebrow">Thư viện</p>
            <h2 id="gridTitle">Tất cả phim</h2>
          </div>
          <span class="result-count" id="resultCount"></span>
        </div>
        <div class="movie-grid" id="movieGrid" aria-live="polite"></div>
      </section>
    </main>
    <nav class="mobile-tabbar" id="mobileTabbar" aria-label="Điều hướng nhanh trên điện thoại">
      <button type="button" id="mobileHomeButton" data-focusable aria-label="Trang chủ"><span aria-hidden="true">⌂</span><small>Trang chủ</small></button>
      <button type="button" id="mobileSeriesButton" data-focusable aria-label="Phim bộ"><span aria-hidden="true">▣</span><small>Phim bộ</small></button>
      <button type="button" id="mobileContinueButton" data-focusable aria-label="Đang xem"><span aria-hidden="true">▶</span><small>Đang xem</small></button>
      <button type="button" id="mobileFavoritesButton" data-focusable aria-label="Yêu thích"><span aria-hidden="true">♡</span><small>Yêu thích</small></button>
    </nav>
  </div>

  <section class="detail-view" id="detailView" hidden aria-modal="true" role="dialog" aria-labelledby="detailTitle">
    <div class="detail-backdrop" id="detailBackdrop"></div>
    <article class="detail-panel">
      <button class="icon-button close-button" id="closeDetailButton" type="button" aria-label="Đóng chi tiết" data-focusable>×</button>
      <div class="detail-poster-wrap">
        <img class="detail-poster" id="detailPoster" alt="">
      </div>
      <div class="detail-info">
        <p class="eyebrow" id="detailCategory"></p>
        <h2 id="detailTitle"></h2>
        <p class="original-title" id="detailOriginalTitle"></p>
        <p id="detailDescription"></p>
        <div class="detail-meta" id="detailMeta"></div>
        <div class="detail-actions">
          <button class="primary-button" id="playButton" type="button" data-focusable>Xem ngay</button>
          <button class="secondary-button" id="favoriteButton" type="button" data-focusable>Yêu thích</button>
          <button class="secondary-button" id="shareButton" type="button" data-focusable>Chia sẻ</button>
          <button class="ghost-button" id="clearMovieProgressButton" type="button" data-focusable>Xóa tiến trình</button>
        </div>
        <div class="rating-box" id="ratingBox" aria-label="Đánh giá phim"></div>
        <div class="watch-hint">Trên TV dùng mũi tên và OK để chọn phần/tập. Trong trình phát: Back để thoát, N/P để đổi tập. Một số nguồn nhúng có điều khiển riêng.</div>
        <section class="season-picker" aria-labelledby="seasonPickerTitle">
          <div class="season-picker-header">
            <div>
              <p class="eyebrow">CHỌN NỘI DUNG</p>
              <h3 id="seasonPickerTitle">Các phần phim</h3>
            </div>
            <span id="seasonCount" class="season-count"></span>
          </div>
          <p class="season-picker-help">Chọn một phần để xem danh sách tập, bản Vietsub hoặc Lồng tiếng.</p>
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
              <p class="eyebrow">XEM TẬP</p>
              <h3 id="episodeSectionTitle">Danh sách tập</h3>
            </div>
            <form class="episode-jump" id="episodeJumpForm" autocomplete="off">
              <label for="episodeJumpInput">Đến tập</label>
              <input id="episodeJumpInput" type="number" min="1" step="1" placeholder="Số tập" inputmode="numeric" data-focusable>
              <button class="secondary-button compact" type="submit" data-focusable>Đi đến</button>
            </form>
          </div>
          <div class="episode-pages" id="detailEpisodePages">
            <button class="ghost-button compact" id="detailPagePrev" type="button" data-focusable>← 48 tập trước</button>
            <label class="episode-page-label">Nhóm tập <select id="detailPageSelect" aria-label="Chọn nhóm tập" data-focusable></select></label>
            <span id="detailEpisodeRange" aria-live="polite"></span>
            <button class="ghost-button compact" id="detailPageNext" type="button" data-focusable>48 tập sau →</button>
          </div>
          <div class="episode-grid" id="episodeGrid"></div>
        </section>
        <section class="comments-panel">
          <div class="section-heading compact-heading">
            <h3>Bình luận cục bộ</h3>
            <span>Lưu trên trình duyệt này</span>
          </div>
          <form class="comment-form" id="commentForm">
            <input id="commentInput" type="text" placeholder="Viết cảm nhận của bạn..." data-focusable>
            <button class="secondary-button compact" type="submit" data-focusable>Gửi</button>
          </form>
          <div class="comment-list" id="commentList"></div>
        </section>
        <section class="related-panel">
          <div class="section-heading compact-heading">
            <h3>Phim đề xuất</h3>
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
            <button class="player-control-button" id="playerCloseButton" type="button" aria-label="Thoát trình phát" data-focusable>← Quay lại</button>
            <button class="player-control-button" id="playerEmbedButton" type="button" aria-label="Chuyển remote vào trình phát nhúng" data-focusable hidden>Điều khiển video</button>
            <button class="player-control-button" id="playerFullscreenButton" type="button" aria-label="Toàn màn hình" data-focusable>Toàn màn hình</button>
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
            <img class="watch-channel-avatar" id="playerChannelPoster" src="logo.svg" alt="" width="52" height="52" loading="lazy">
            <div class="watch-channel-copy">
              <strong>V Hub Cinema</strong>
              <span id="playerChannelSubtitle">Chọn phần và tập trong danh sách bên cạnh</span>
            </div>
            <div class="watch-channel-actions">
              <button class="watch-pill" id="playerFavoriteButton" type="button" data-focusable aria-pressed="false">♡ Lưu phim</button>
              <button class="watch-pill" id="playerShareButton" type="button" data-focusable>↗ Chia sẻ</button>
            </div>
          </div>
          <div class="watch-actions">
            <button class="secondary-button compact" id="playerPrevButton" type="button" data-focusable>← Tập trước</button>
            <button class="secondary-button compact" id="playerNextButton" type="button" data-focusable>Tập tiếp →</button>
            <button class="ghost-button compact" id="playerDetailButton" type="button" data-focusable>Chi tiết phim</button>
            <button class="ghost-button compact episode-toggle" id="playerEpisodeToggle" type="button" aria-controls="watchSidebar" aria-expanded="false" data-focusable>☷ Danh sách tập</button>
            <button class="ghost-button compact" id="playerMarkDoneButton" type="button" hidden data-focusable>✓ Đã xem xong tập này</button>
          </div>
        </section>
        <div class="auto-next-banner" id="autoNextBanner" hidden aria-live="polite" role="status">
          <div class="auto-next-copy">
            <strong id="autoNextTitle">Tập tiếp theo</strong>
            <span id="autoNextCountdown">Tự chuyển sau 5 giây</span>
          </div>
          <button class="primary-button compact" id="autoNextPlayButton" type="button" data-focusable>Phát ngay</button>
          <button class="ghost-button compact" id="autoNextCancelButton" type="button" data-focusable>Hủy</button>
        </div>
      </div>
      <aside class="watch-sidebar" id="watchSidebar" aria-label="Danh sách tập">
        <div class="section-heading compact-heading">
          <h3>Các tập phim</h3>
          <span id="playerEpisodeCount"></span>
        </div>
        <label class="player-season-label">Chọn phần
          <select id="playerSeasonSelect" aria-label="Chọn phần của phim" data-focusable></select>
        </label>
        <div class="episode-pages player-episode-pages" id="playerEpisodePages">
          <button class="ghost-button compact" id="playerPagePrev" type="button" data-focusable>← Trước</button>
          <label class="episode-page-label player-page-label">Nhóm <select id="playerPageSelect" aria-label="Chọn nhóm tập trong trình phát" data-focusable></select></label>
          <span id="playerEpisodeRange" aria-live="polite"></span>
          <button class="ghost-button compact" id="playerPageNext" type="button" data-focusable>Sau →</button>
        </div>
        <div class="watch-episode-list" id="playerEpisodeList"></div>
      </aside>
    </div>
  </section>

  <aside class="assistant-panel" id="assistantPanel" hidden aria-label="AI Assistant">
    <div class="panel-header">
      <div>
        <p class="eyebrow">Groq AI</p>
        <h2>AI Assistant</h2>
      </div>
      <button class="icon-button" id="closeAssistantButton" type="button" aria-label="Đóng AI Assistant" data-focusable>×</button>
    </div>
    <label class="setting-field">
      <span>Groq API Key</span>
      <input id="groqKeyInput" type="password" placeholder="gsk_... hoặc để trống dùng AI offline" autocomplete="off" data-focusable>
    </label>
    <div class="quick-prompts" id="quickPrompts"></div>
    <div class="chat-log" id="chatLog" aria-live="polite"></div>
    <form class="chat-form" id="chatForm">
      <textarea id="chatInput" rows="3" placeholder="Ví dụ: gợi ý phim anime buồn nhưng đẹp hình ảnh..." data-focusable></textarea>
      <button class="primary-button compact" type="submit" data-focusable>Gửi</button>
    </form>
  </aside>

  <aside class="admin-panel" id="adminPanel" hidden aria-label="Quản lý phim">
    <div class="panel-header">
      <div>
        <p class="eyebrow">Movie builder</p>
        <h2>Thêm phim mới</h2>
      </div>
      <button class="icon-button" id="closeAdminButton" type="button" aria-label="Đóng quản lý phim" data-focusable>×</button>
    </div>

    <form class="movie-form" id="movieForm">
      <div class="form-grid">
        <label><span>Tên phim</span><input name="title" required data-focusable></label>
        <label><span>Tên gốc</span><input name="originalTitle" data-focusable></label>
        <label><span>Thumbnail</span><input name="thumbnail" type="url" required data-focusable></label>
        <label><span>Banner</span><input name="banner" type="url" data-focusable></label>
        <label><span>Thể loại</span><input name="genres" placeholder="Anime, Phiêu lưu" required data-focusable></label>
        <label><span>Quốc gia</span><input name="country" placeholder="Nhật Bản" data-focusable></label>
        <label><span>Năm phát hành</span><input name="year" type="number" min="1900" max="2100" data-focusable></label>
        <label><span>Trạng thái</span><input name="status" placeholder="Đang chiếu / Hoàn thành" data-focusable></label>
      </div>
      <label><span>Mô tả</span><textarea name="description" rows="4" required data-focusable></textarea></label>
      <label><span>Danh sách tập và link nhúng</span><textarea name="episodes" rows="8" placeholder="Episode 1: https://...&#10;Episode 2: https://..." required data-focusable></textarea></label>
      <div class="form-actions">
        <button class="primary-button" type="submit" data-focusable>Thêm vào web</button>
        <button class="secondary-button" id="exportMoviesButton" type="button" data-focusable>Xuất JSON</button>
        <button class="ghost-button" id="clearImportedButton" type="button" data-focusable>Xóa phim import</button>
      </div>
    </form>

    <div class="import-box">
      <div class="section-heading compact-heading">
        <h3>Import nhanh JSON</h3>
        <span>Dán object hoặc array phim</span>
      </div>
      <textarea id="jsonImportInput" rows="9" placeholder='[{ "title": "...", "thumbnail": "...", "seasons": [...] }]' data-focusable></textarea>
      <button class="secondary-button" id="importJsonButton" type="button" data-focusable>Validate &amp; Import</button>
      <pre id="importResult" aria-live="polite"></pre>
    </div>
  </aside>

  <aside class="history-panel" id="historyPanel" hidden aria-label="Lịch sử xem">
    <div class="panel-header">
      <div>
        <p class="eyebrow">Watch log</p>
        <h2>Lịch sử xem</h2>
      </div>
      <button class="icon-button" id="closeHistoryButton" type="button" aria-label="Đóng lịch sử" data-focusable>×</button>
    </div>
    <div class="history-list" id="historyList"></div>
  </aside>

  <div class="modal" id="finishedModal" hidden role="dialog" aria-modal="true" aria-labelledby="finishedTitle">
    <div class="modal-card">
      <p class="eyebrow">Hoàn thành</p>
      <h2 id="finishedTitle">Bộ phim đã xem xong.</h2>
      <div class="modal-actions">
        <button class="primary-button" id="replayButton" type="button" data-focusable>Xem lại</button>
        <button class="secondary-button" id="showRecommendationsButton" type="button" data-focusable>Phim đề xuất</button>
        <button class="ghost-button" id="closeFinishedButton" type="button" data-focusable>Đóng</button>
      </div>
    </div>
  </div>

  <div class="toast" id="toast" hidden role="status" aria-live="polite"></div>
"##;
