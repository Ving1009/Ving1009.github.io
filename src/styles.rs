// Consolidated V Hub Cinema stylesheet (injected at boot from Rust WebAssembly).
pub const APP_STYLES: &str = r####"
/* === styles.css === */
:root {
  color-scheme: dark;
  --bg: #070706;
  --bg-2: #12100d;
  --panel: rgba(25, 24, 21, 0.88);
  --panel-solid: #181713;
  --panel-2: #241f18;
  --line: rgba(255, 255, 255, 0.12);
  --text: #fff8ec;
  --muted: #c7bda9;
  --soft: #8e8370;
  --accent: #d9472f;
  --accent-2: #f5c16c;
  --good: #4bd38b;
  --danger: #ff5b6e;
  --focus: #fff1bd;
  --shadow: 0 34px 90px rgba(0, 0, 0, 0.62);
  --rail-width: clamp(230px, 18vw, 320px);
  --radius: 22px;
}

:root[data-theme="amoled"] {
  --bg: #000000;
  --bg-2: #050505;
  --panel: rgba(8, 8, 8, 0.92);
  --panel-solid: #090909;
  --panel-2: #111111;
  --line: rgba(255, 255, 255, 0.14);
  --text: #ffffff;
  --muted: #c9c9c9;
  --soft: #8d8d8d;
  --accent: #ff3131;
  --accent-2: #f4d06f;
  --focus: #ffffff;
}

* {
  box-sizing: border-box;
}

[hidden] {
  display: none !important;
}

html {
  min-height: 100%;
  background: var(--bg);
  -webkit-text-size-adjust: 100%;
}

body {
  min-height: 100vh;
  margin: 0;
  overflow-x: hidden;
  background: var(--bg);
  color: var(--text);
  font-family: system-ui, -apple-system, "Segoe UI", Roboto, Arial, sans-serif;
  font-size: clamp(16px, 1.05vw, 22px);
  -webkit-font-smoothing: antialiased;
}

body.modal-open,
body.player-open {
  overflow: hidden;
}

button,
input,
select,
textarea {
  font: inherit;
}

button,
select {
  cursor: pointer;
}

button,
input,
select,
textarea,
video,
iframe {
  -webkit-tap-highlight-color: transparent;
}

button {
  touch-action: manipulation;
}

img {
  display: block;
  max-width: 100%;
}

.sr-only {
  position: absolute;
  width: 1px;
  height: 1px;
  padding: 0;
  margin: -1px;
  overflow: hidden;
  clip: rect(0, 0, 0, 0);
  white-space: nowrap;
  border: 0;
}

.app-shell {
  display: grid;
  grid-template-columns: var(--rail-width) minmax(0, 1fr);
  min-height: 100vh;
}

.side-rail {
  position: sticky;
  top: 0;
  display: grid;
  grid-template-rows: auto minmax(0, 1fr) auto;
  gap: 26px;
  height: 100vh;
  padding: clamp(18px, 2vw, 34px);
  border-right: 1px solid var(--line);
  background:
    linear-gradient(180deg, rgba(255, 255, 255, 0.06), transparent 26%),
    rgba(5, 5, 5, 0.74);
  backdrop-filter: blur(24px);
}

.brand {
  display: flex;
  align-items: center;
  gap: 14px;
  width: 100%;
  min-height: 72px;
  padding: 10px;
  border: 0;
  border-radius: 20px;
  background: transparent;
  color: var(--text);
  text-align: left;
  outline: none;
}

.brand-mark {
  display: inline-grid;
  place-items: center;
  width: clamp(54px, 4.2vw, 72px);
  aspect-ratio: 1;
  border-radius: 18px;
  background:
    radial-gradient(circle at 35% 25%, #fff0b8, transparent 30%),
    linear-gradient(135deg, var(--accent-2), var(--accent));
  color: #160905;
  font-family: "Space Grotesk", sans-serif;
  font-size: 1.45em;
  font-weight: 800;
  box-shadow: 0 18px 42px rgba(217, 71, 47, 0.35);
}

.brand strong {
  display: block;
  font-family: inherit;
  font-size: 1.28em;
  letter-spacing: -0.03em;
}

.brand small {
  display: block;
  color: var(--soft);
  font-weight: 700;
  text-transform: uppercase;
  letter-spacing: 0.12em;
}

.nav-list,
.rail-actions {
  display: grid;
  align-content: start;
  gap: 10px;
  min-width: 0;
}

.category-picker {
  display: grid;
  gap: 8px;
  color: var(--muted);
  font-size: 0.82em;
  font-weight: 900;
}

.category-picker select {
  min-height: 56px;
  border-radius: 16px;
  background: rgba(255, 255, 255, 0.08);
  font-weight: 900;
}

.nav-button-list {
  display: grid;
  gap: 10px;
}

.nav-button,
.rail-button,
.chip-button {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 12px;
  width: 100%;
  min-height: 52px;
  padding: 0 16px;
  border: 1px solid transparent;
  border-radius: 16px;
  background: transparent;
  color: var(--muted);
  text-align: left;
  outline: none;
  transition: transform 180ms ease, border-color 180ms ease, background 180ms ease, color 180ms ease;
}

.nav-button.active,
.nav-button:hover,
.rail-button.active,
.rail-button:hover,
.chip-button:hover {
  background: rgba(255, 255, 255, 0.08);
  color: var(--text);
}

.nav-button.active {
  border-color: rgba(245, 193, 108, 0.48);
  box-shadow: inset 4px 0 0 var(--accent-2);
}

.nav-count {
  color: var(--soft);
  font-size: 0.82em;
  font-weight: 800;
}

.main-stage {
  min-width: 0;
  padding: clamp(22px, 3vw, 56px);
}

.topbar {
  display: grid;
  grid-template-columns: minmax(250px, 0.82fr) minmax(320px, 1fr);
  gap: clamp(18px, 2.4vw, 34px);
  align-items: end;
  margin-bottom: clamp(22px, 3vw, 46px);
}

.eyebrow {
  margin: 0 0 8px;
  color: var(--accent-2);
  font-size: 0.78em;
  font-weight: 900;
  letter-spacing: 0.12em;
  text-transform: uppercase;
}

h1,
h2,
h3,
p {
  overflow-wrap: anywhere;
}

h1,
h2,
h3 {
  font-family: inherit;
  letter-spacing: -0.05em;
}

h1 {
  margin: 0;
  max-width: 10ch;
  font-size: clamp(46px, 6vw, 104px);
  line-height: 0.92;
}

h2 {
  margin: 0;
  font-size: clamp(28px, 3vw, 56px);
  line-height: 1;
}

h3 {
  margin: 0;
  font-size: clamp(22px, 1.6vw, 32px);
}

.search-console {
  display: grid;
  grid-template-columns: minmax(0, 1fr) auto;
  gap: 12px;
  align-items: center;
  padding: 8px;
  border: 1px solid var(--line);
  border-radius: 24px;
  background: rgba(255, 255, 255, 0.06);
  box-shadow: inset 0 1px 0 rgba(255, 255, 255, 0.08);
}

input,
select,
textarea {
  width: 100%;
  border: 1px solid var(--line);
  border-radius: 16px;
  background: rgba(0, 0, 0, 0.32);
  color: var(--text);
  outline: none;
}

select {
  color-scheme: dark;
}

select option {
  background: #121212;
  color: #fff8ec;
}

select option:checked {
  background: var(--accent);
  color: #06181a;
}

input,
select {
  min-height: 54px;
  padding: 0 16px;
}

textarea {
  padding: 14px 16px;
  resize: vertical;
}

input::placeholder,
textarea::placeholder {
  color: color-mix(in srgb, var(--muted), transparent 22%);
}

.search-console input {
  border: 0;
  background: transparent;
  font-size: 1.02em;
}

.primary-button,
.secondary-button,
.ghost-button,
.icon-button {
  min-height: 54px;
  border: 1px solid transparent;
  border-radius: 16px;
  outline: none;
  font-weight: 900;
  transition: transform 180ms ease, box-shadow 180ms ease, border-color 180ms ease, background 180ms ease;
}

.primary-button,
.secondary-button,
.ghost-button {
  padding: 0 clamp(18px, 2vw, 30px);
}

.primary-button {
  background:
    radial-gradient(circle at 28% 12%, rgba(255, 255, 255, 0.28), transparent 24%),
    linear-gradient(135deg, var(--accent-2), var(--accent));
  color: #170804;
  box-shadow: 0 18px 46px rgba(217, 71, 47, 0.28);
}

.secondary-button {
  background: rgba(255, 255, 255, 0.09);
  color: var(--text);
  border-color: var(--line);
}

.ghost-button {
  background: transparent;
  color: var(--muted);
  border-color: var(--line);
}

.compact {
  min-height: 44px;
  padding: 0 16px;
  font-size: 0.88em;
}

.icon-button {
  display: inline-grid;
  place-items: center;
  width: 54px;
  padding: 0;
  background: rgba(0, 0, 0, 0.38);
  color: var(--text);
  border-color: var(--line);
  font-size: 1.38em;
}

.hero {
  position: relative;
  isolation: isolate;
  min-height: clamp(380px, 46vw, 650px);
  margin-bottom: clamp(26px, 3.2vw, 56px);
  overflow: hidden;
  border: 1px solid var(--line);
  border-radius: clamp(26px, 4vw, 52px);
  background:
    linear-gradient(90deg, rgba(6, 6, 6, 0.94), rgba(6, 6, 6, 0.6) 45%, rgba(6, 6, 6, 0.12)),
    var(--hero-image) center / cover;
  box-shadow: var(--shadow);
}

.hero::before {
  content: "";
  position: absolute;
  inset: auto 4% -25% auto;
  z-index: -1;
  width: 45%;
  aspect-ratio: 1;
  border-radius: 50%;
  background: radial-gradient(circle, rgba(245, 193, 108, 0.2), transparent 64%);
  filter: blur(8px);
}

.hero-copy {
  display: grid;
  align-content: end;
  gap: 18px;
  width: min(780px, 66%);
  min-height: inherit;
  padding: clamp(28px, 5vw, 78px);
}

.hero-copy h2 {
  max-width: 12ch;
  font-size: clamp(48px, 7vw, 116px);
}

.hero-copy p:not(.eyebrow) {
  max-width: 62ch;
  margin: 0;
  color: var(--muted);
  font-size: clamp(17px, 1.25vw, 24px);
  line-height: 1.55;
}

.hero-actions,
.detail-actions,
.form-actions,
.modal-actions {
  display: flex;
  flex-wrap: wrap;
  gap: 12px;
}

.filter-bar {
  display: grid;
  grid-template-columns: repeat(6, minmax(130px, 1fr));
  gap: 12px;
  margin-bottom: clamp(26px, 3vw, 48px);
  padding: 14px;
  border: 1px solid var(--line);
  border-radius: 28px;
  background: rgba(255, 255, 255, 0.045);
}

.filter-bar label,
.setting-field,
.movie-form label {
  display: grid;
  gap: 8px;
  color: var(--muted);
  font-size: 0.82em;
  font-weight: 800;
}

.section-heading {
  display: flex;
  align-items: end;
  justify-content: space-between;
  gap: 18px;
  margin-bottom: 18px;
}

.compact-heading {
  align-items: center;
  margin-bottom: 12px;
}

.compact-heading span,
.result-count {
  color: var(--soft);
  font-size: 0.9em;
  font-weight: 700;
}

.shelf {
  margin-bottom: clamp(28px, 4vw, 64px);
  content-visibility: auto;
  contain-intrinsic-size: 720px;
}

.movie-grid,
.movie-row {
  display: grid;
  gap: clamp(14px, 1.4vw, 24px);
}

.movie-grid {
  grid-template-columns: repeat(auto-fill, minmax(clamp(180px, 15vw, 270px), 1fr));
}

.movie-row {
  grid-auto-flow: column;
  grid-auto-columns: minmax(clamp(190px, 17vw, 280px), 1fr);
  overflow-x: auto;
  padding: 6px 2px 16px;
  scrollbar-color: var(--line) transparent;
}

.mini-row {
  grid-auto-columns: minmax(150px, 210px);
}

.movie-card {
  position: relative;
  display: grid;
  grid-template-rows: auto minmax(0, 1fr);
  min-width: 0;
  overflow: hidden;
  border: 1px solid var(--line);
  border-radius: 24px;
  background: linear-gradient(180deg, rgba(255, 255, 255, 0.065), rgba(255, 255, 255, 0.025));
  color: var(--text);
  text-align: left;
  outline: none;
  box-shadow: 0 18px 48px rgba(0, 0, 0, 0.28);
  transform-origin: center;
  transition: transform 180ms ease, border-color 180ms ease, background 180ms ease, box-shadow 180ms ease;
}

.movie-card:hover,
.movie-card:focus,
.movie-card.focus-visible {
  z-index: 3;
  transform: translateY(-6px) scale(1.035);
  border-color: color-mix(in srgb, var(--focus), transparent 18%);
  box-shadow: 0 28px 70px rgba(0, 0, 0, 0.55);
}

.poster-wrap {
  position: relative;
  display: block;
  overflow: hidden;
  background: #181818;
}

.poster {
  width: 100%;
  aspect-ratio: 2 / 3;
  object-fit: cover;
  transform: scale(1.001);
  transition: transform 260ms ease, filter 260ms ease;
}

.movie-card:hover .poster,
.movie-card:focus .poster {
  transform: scale(1.06);
  filter: saturate(1.12) contrast(1.05);
}

.poster-glow {
  position: absolute;
  inset: 0;
  background: linear-gradient(180deg, transparent 45%, rgba(0, 0, 0, 0.82));
  opacity: 0.72;
}

.movie-body {
  display: grid;
  gap: 8px;
  padding: 14px;
}

.movie-kicker,
.movie-stat {
  color: var(--accent-2);
  font-size: 0.74em;
  font-weight: 900;
  letter-spacing: 0.08em;
  text-transform: uppercase;
}

.movie-stat {
  color: var(--muted);
  letter-spacing: 0;
  text-transform: none;
}

.movie-stat strong {
  color: var(--accent-2);
}

.movie-title {
  display: -webkit-box;
  overflow: hidden;
  color: var(--text);
  font-family: inherit;
  font-size: clamp(20px, 1.35vw, 30px);
  font-weight: 700;
  line-height: 1.02;
  letter-spacing: -0.04em;
  -webkit-line-clamp: 2;
  -webkit-box-orient: vertical;
}

.movie-desc {
  display: -webkit-box;
  min-height: 3.8em;
  overflow: hidden;
  color: var(--muted);
  font-size: 0.86em;
  line-height: 1.28;
  -webkit-line-clamp: 3;
  -webkit-box-orient: vertical;
}

.badge-line {
  display: flex;
  flex-wrap: wrap;
  gap: 7px;
}

.badge {
  display: inline-flex;
  align-items: center;
  min-height: 28px;
  padding: 4px 9px;
  border: 1px solid rgba(255, 255, 255, 0.08);
  border-radius: 999px;
  background: rgba(255, 255, 255, 0.08);
  color: var(--muted);
  font-size: 0.72em;
  font-weight: 800;
}

.badge.progress {
  color: #baffe0;
  background: rgba(75, 211, 139, 0.16);
}

.badge.favorite,
.rating-badge {
  color: #ffe6ab;
  background: rgba(245, 193, 108, 0.16);
}

.badge.watched {
  color: #bfe7ff;
  background: rgba(80, 165, 255, 0.16);
}

.hover-cta {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  min-height: 38px;
  margin-top: 4px;
  border-radius: 12px;
  background: rgba(101, 222, 201, 0.14);
  color: var(--accent);
  font-size: 0.82em;
  font-weight: 900;
}

.continue-card {
  display: grid;
  gap: 10px;
  min-width: 0;
  overflow: hidden;
  border: 1px solid var(--line);
  border-radius: 22px;
  background: rgba(255, 255, 255, 0.045);
  color: var(--text);
  text-align: left;
  outline: none;
}

.continue-thumb-wrap {
  position: relative;
  overflow: hidden;
  background: #101010;
}

.continue-thumb {
  width: 100%;
  aspect-ratio: 16 / 9;
  object-fit: cover;
}

.continue-progress {
  position: absolute;
  left: 0;
  bottom: 0;
  height: 5px;
  min-width: 14px;
  background: linear-gradient(90deg, var(--accent), var(--accent-2));
}

.continue-info {
  display: grid;
  gap: 4px;
  padding: 0 12px 14px;
}

.continue-info strong,
.continue-info span {
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.continue-info span {
  color: var(--muted);
  font-size: 0.85em;
}

.empty-state,
.empty-note {
  grid-column: 1 / -1;
  margin: 0;
  padding: 28px;
  border: 1px dashed var(--line);
  border-radius: 22px;
  background: rgba(255, 255, 255, 0.04);
  color: var(--muted);
}

.detail-view {
  position: fixed;
  inset: 0;
  z-index: 40;
  overflow: auto;
  background: rgba(0, 0, 0, 0.88);
}

.detail-backdrop {
  position: fixed;
  inset: 0;
  background-size: cover;
  background-position: center;
  opacity: 0.22;
  filter: blur(18px) saturate(1.25);
  transform: scale(1.04);
}

.detail-panel {
  position: relative;
  display: grid;
  grid-template-columns: minmax(220px, 0.34fr) minmax(0, 1fr);
  gap: clamp(24px, 4vw, 72px);
  min-height: 100vh;
  padding: clamp(24px, 5vw, 86px);
}

.close-button {
  position: fixed;
  top: clamp(16px, 2vw, 30px);
  right: clamp(16px, 2vw, 30px);
  z-index: 3;
}

.detail-poster-wrap {
  align-self: start;
  position: sticky;
  top: clamp(24px, 5vw, 86px);
}

.detail-poster {
  width: min(100%, 430px);
  aspect-ratio: 2 / 3;
  border: 1px solid var(--line);
  border-radius: 30px;
  object-fit: cover;
  box-shadow: var(--shadow);
}

.detail-info {
  align-self: center;
  min-width: 0;
}

.detail-info h2 {
  max-width: 16ch;
  font-size: clamp(42px, 6vw, 108px);
}

.original-title {
  margin: 8px 0 0;
  color: var(--accent-2);
  font-weight: 900;
}

.detail-info > p:not(.eyebrow):not(.original-title) {
  max-width: 78ch;
  color: var(--muted);
  font-size: clamp(17px, 1.2vw, 24px);
  line-height: 1.6;
}

.detail-meta {
  display: flex;
  flex-wrap: wrap;
  gap: 10px;
  margin: 22px 0;
}

.watch-hint {
  margin: 18px 0;
  padding: 14px 16px;
  border: 1px solid rgba(245, 193, 108, 0.24);
  border-radius: 18px;
  background: rgba(245, 193, 108, 0.08);
  color: var(--muted);
  font-size: 0.9em;
}

.rating-box {
  display: grid;
  gap: 10px;
  margin: 20px 0;
}

.rating-label {
  color: var(--muted);
  font-weight: 900;
}

.rating-buttons {
  display: flex;
  flex-wrap: wrap;
  gap: 8px;
}

.rating-button {
  display: inline-grid;
  place-items: center;
  width: 42px;
  min-height: 42px;
  border: 1px solid var(--line);
  border-radius: 50%;
  background: rgba(255, 255, 255, 0.06);
  color: var(--muted);
  outline: none;
  font-weight: 900;
}

.rating-button.active {
  background: var(--accent-2);
  color: #150b04;
}

.season-tabs {
  display: flex;
  gap: 10px;
  overflow-x: auto;
  padding: 14px 0;
}

.season-button,
.episode-button {
  border: 1px solid var(--line);
  border-radius: 18px;
  background: rgba(255, 255, 255, 0.06);
  color: var(--text);
  outline: none;
}

.season-button {
  flex: 0 0 auto;
  min-height: 50px;
  padding: 0 18px;
  font-weight: 900;
}

.season-button.active {
  border-color: var(--accent-2);
  background: rgba(245, 193, 108, 0.16);
}

.episode-grid {
  display: grid;
  grid-template-columns: repeat(auto-fill, minmax(180px, 1fr));
  gap: 10px;
  margin-bottom: 26px;
}

.episode-button {
  display: grid;
  align-content: center;
  gap: 8px;
  min-height: 94px;
  padding: 14px;
  text-align: left;
}

.episode-button small {
  color: var(--muted);
}

.episode-button.current {
  border-color: var(--accent-2);
  background: rgba(245, 193, 108, 0.12);
}

.episode-button.watched {
  border-color: rgba(75, 211, 139, 0.58);
}

.episode-progress {
  display: block;
  height: 4px;
  overflow: hidden;
  border-radius: 999px;
  background: rgba(255, 255, 255, 0.14);
}

.episode-progress i {
  display: block;
  height: 100%;
  border-radius: inherit;
  background: var(--good);
}

.comments-panel,
.related-panel,
.import-box {
  margin-top: 28px;
  padding: clamp(16px, 2vw, 24px);
  border: 1px solid var(--line);
  border-radius: 26px;
  background: rgba(0, 0, 0, 0.24);
}

.comment-form,
.chat-form {
  display: grid;
  grid-template-columns: minmax(0, 1fr) auto;
  gap: 10px;
  align-items: end;
}

.comment-list {
  display: grid;
  gap: 10px;
  margin-top: 14px;
}

.comment-item {
  display: grid;
  gap: 4px;
  padding: 14px;
  border-radius: 18px;
  background: rgba(255, 255, 255, 0.06);
}

.comment-item time {
  color: var(--soft);
  font-size: 0.78em;
}

.comment-item p {
  margin: 0;
  color: var(--muted);
}

.player-view {
  position: fixed;
  inset: 0;
  z-index: 90;
  overflow: auto;
  background:
    linear-gradient(180deg, rgba(0, 0, 0, 0.96), rgba(7, 7, 6, 0.96)),
    var(--bg);
  color: var(--text);
}

.player-page {
  display: grid;
  grid-template-columns: minmax(0, 1fr) minmax(280px, 420px);
  gap: clamp(16px, 2vw, 28px);
  width: min(1780px, 100%);
  min-height: 100%;
  margin: 0 auto;
  padding: max(14px, env(safe-area-inset-top)) clamp(14px, 2.4vw, 34px) max(28px, env(safe-area-inset-bottom));
}

.watch-column {
  min-width: 0;
}

.player-controls {
  position: absolute;
  top: max(14px, env(safe-area-inset-top));
  right: max(14px, env(safe-area-inset-right));
  display: flex;
  gap: 10px;
  z-index: 3;
  opacity: 1;
  transform: translateY(0);
  transition: opacity 180ms ease, transform 180ms ease;
}

.player-view.controls-hidden .player-controls {
  pointer-events: none;
  opacity: 0;
  transform: translateY(-10px);
}

.player-control-button {
  min-height: 42px;
  padding: 0 14px;
  border: 1px solid rgba(255, 255, 255, 0.26);
  border-radius: 999px;
  background: rgba(10, 10, 10, 0.72);
  color: #ffffff;
  font-size: 0.86em;
  font-weight: 800;
  outline: none;
  backdrop-filter: blur(12px);
}

.player-control-button:hover,
.player-control-button:focus {
  background: rgba(217, 71, 47, 0.9);
}

.clean-player-frame {
  position: sticky;
  top: max(14px, env(safe-area-inset-top));
  width: 100%;
  aspect-ratio: 16 / 9;
  overflow: hidden;
  border-radius: 18px;
  background: #000;
  box-shadow: 0 24px 70px rgba(0, 0, 0, 0.52);
}

.clean-player-frame video,
.clean-player-frame iframe {
  position: absolute;
  inset: 0;
  display: block;
  width: 100%;
  height: 100%;
  max-width: none;
  max-height: none;
  border: 0;
  background: #000;
  object-fit: contain;
}

.clean-player-frame video[hidden],
.clean-player-frame iframe[hidden] {
  display: none !important;
}

.watch-info {
  display: grid;
  gap: 10px;
  padding: 18px 2px 10px;
}

.watch-info h2 {
  margin: 0;
  font-size: clamp(24px, 2.4vw, 42px);
  line-height: 1.1;
  letter-spacing: 0;
}

.watch-meta {
  margin: 0;
  color: var(--muted);
  font-size: 0.95em;
  line-height: 1.45;
}

.watch-actions {
  display: flex;
  flex-wrap: wrap;
  gap: 10px;
  margin-top: 4px;
}

.watch-sidebar {
  align-self: start;
  position: sticky;
  top: max(14px, env(safe-area-inset-top));
  max-height: calc(100vh - 28px);
  overflow: auto;
  padding: 14px;
  border: 1px solid var(--line);
  border-radius: 18px;
  background: rgba(255, 255, 255, 0.045);
}

.watch-episode-list {
  display: grid;
  gap: 8px;
}

.watch-episode-button {
  display: grid;
  grid-template-columns: 82px minmax(0, 1fr);
  gap: 10px;
  align-items: center;
  width: 100%;
  min-height: 78px;
  padding: 8px;
  border: 1px solid transparent;
  border-radius: 12px;
  background: transparent;
  color: var(--text);
  text-align: left;
  outline: none;
}

.watch-episode-button:hover,
.watch-episode-button:focus,
.watch-episode-button.current {
  border-color: rgba(255, 255, 255, 0.12);
  background: rgba(255, 255, 255, 0.08);
}

.watch-episode-button.current {
  border-color: rgba(245, 193, 108, 0.48);
}

.watch-episode-thumb {
  display: grid;
  place-items: center;
  width: 82px;
  aspect-ratio: 16 / 9;
  overflow: hidden;
  border-radius: 8px;
  background:
    linear-gradient(135deg, rgba(245, 193, 108, 0.26), rgba(217, 71, 47, 0.26)),
    #111;
  color: var(--accent-2);
  font-size: 0.78em;
  font-weight: 900;
}

.watch-episode-copy {
  display: grid;
  gap: 4px;
  min-width: 0;
}

.watch-episode-copy strong,
.watch-episode-copy span {
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.watch-episode-copy strong {
  font-size: 0.9em;
}

.watch-episode-copy span {
  color: var(--muted);
  font-size: 0.78em;
}

.player-view:fullscreen,
.clean-player-frame:fullscreen,
.clean-player-frame video:fullscreen,
.clean-player-frame iframe:fullscreen {
  width: 100vw;
  height: 100vh;
  background: #000;
}

.player-view:fullscreen {
  overflow: hidden;
}

.player-view:fullscreen .player-page {
  display: block;
  width: 100vw;
  height: 100vh;
  padding: 0;
}

.player-view:fullscreen .watch-column {
  height: 100vh;
}

.player-view:fullscreen .clean-player-frame {
  position: fixed;
  inset: 0;
  width: 100vw;
  height: 100vh;
  aspect-ratio: auto;
  border-radius: 0;
}

.player-view:fullscreen .watch-info,
.player-view:fullscreen .watch-sidebar {
  display: none;
}

.assistant-panel,
.admin-panel,
.history-panel {
  position: fixed;
  top: 0;
  right: 0;
  bottom: 0;
  z-index: 70;
  width: min(720px, 100vw);
  overflow: auto;
  padding: clamp(18px, 3vw, 34px);
  border-left: 1px solid var(--line);
  background:
    radial-gradient(circle at 82% 0%, rgba(217, 71, 47, 0.24), transparent 28rem),
    rgba(8, 8, 8, 0.94);
  box-shadow: -28px 0 90px rgba(0, 0, 0, 0.58);
  backdrop-filter: blur(22px);
  animation: slidePanel 180ms ease-out;
}

@keyframes slidePanel {
  from {
    transform: translateX(40px);
    opacity: 0;
  }
  to {
    transform: translateX(0);
    opacity: 1;
  }
}

.panel-header {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 16px;
  margin-bottom: 20px;
}

.quick-prompts {
  display: flex;
  flex-wrap: wrap;
  gap: 8px;
  margin: 16px 0;
}

.chip-button {
  width: auto;
  min-height: 38px;
  padding: 0 12px;
  border-color: var(--line);
  background: rgba(255, 255, 255, 0.06);
  font-size: 0.85em;
}

.chat-log {
  display: grid;
  align-content: start;
  gap: 10px;
  min-height: 260px;
  max-height: 44vh;
  overflow: auto;
  margin: 18px 0;
  padding: 14px;
  border: 1px solid var(--line);
  border-radius: 24px;
  background: rgba(0, 0, 0, 0.26);
}

.chat-message {
  max-width: 88%;
  padding: 12px 14px;
  border-radius: 18px;
  color: var(--text);
  line-height: 1.45;
}

.chat-message.user {
  justify-self: end;
  background: rgba(101, 222, 201, 0.2);
}

.chat-message.assistant {
  justify-self: start;
  background: rgba(255, 255, 255, 0.08);
}

.movie-form {
  display: grid;
  gap: 16px;
}

.form-grid {
  display: grid;
  grid-template-columns: repeat(2, minmax(0, 1fr));
  gap: 12px;
}

.import-box pre {
  white-space: pre-wrap;
  max-height: 260px;
  overflow: auto;
  margin: 14px 0 0;
  padding: 14px;
  border-radius: 18px;
  background: rgba(0, 0, 0, 0.34);
  color: var(--muted);
}

.history-list {
  display: grid;
  gap: 12px;
}

.history-clear {
  justify-self: start;
}

.history-item {
  display: grid;
  grid-template-columns: 76px minmax(0, 1fr) auto auto;
  gap: 12px;
  align-items: center;
  padding: 12px;
  border: 1px solid var(--line);
  border-radius: 22px;
  background: rgba(255, 255, 255, 0.06);
}

.history-item img {
  width: 76px;
  aspect-ratio: 2 / 3;
  border-radius: 14px;
  object-fit: cover;
}

.history-item div {
  display: grid;
  gap: 4px;
  min-width: 0;
}

.history-item strong,
.history-item span {
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.history-item span {
  color: var(--muted);
  font-size: 0.86em;
}

.modal {
  position: fixed;
  inset: 0;
  z-index: 100;
  display: grid;
  place-items: center;
  padding: 20px;
  background: rgba(0, 0, 0, 0.78);
}

.modal-card {
  width: min(560px, 100%);
  padding: clamp(22px, 4vw, 42px);
  border: 1px solid var(--line);
  border-radius: 32px;
  background:
    radial-gradient(circle at 85% 0%, rgba(245, 193, 108, 0.18), transparent 22rem),
    var(--panel-solid);
  box-shadow: var(--shadow);
}

.modal-card h2 {
  margin-bottom: 18px;
}

.toast {
  position: fixed;
  left: 50%;
  bottom: clamp(18px, 4vw, 52px);
  z-index: 130;
  max-width: min(720px, calc(100vw - 32px));
  padding: 14px 18px;
  border: 1px solid var(--line);
  border-radius: 999px;
  background: rgba(10, 10, 10, 0.92);
  color: var(--text);
  transform: translateX(-50%);
  box-shadow: var(--shadow);
}

[data-focusable]:focus,
button:focus,
input:focus,
select:focus,
textarea:focus,
video:focus,
iframe:focus {
  border-color: var(--focus);
  box-shadow: 0 0 0 4px color-mix(in srgb, var(--focus), transparent 72%);
}

button:disabled {
  cursor: not-allowed;
  opacity: 0.48;
}

@media (max-width: 1180px) {
  .app-shell {
    grid-template-columns: 1fr;
  }

  .side-rail {
    position: static;
    grid-template-columns: auto minmax(0, 1fr);
    grid-template-rows: auto auto;
    height: auto;
    border-right: 0;
    border-bottom: 1px solid var(--line);
  }

  .nav-list {
    grid-auto-flow: column;
    grid-auto-columns: max-content;
    overflow-x: auto;
    align-content: center;
  }

  .category-picker {
    min-width: 220px;
  }

  .nav-button-list {
    display: contents;
  }

  .rail-actions {
    grid-column: 1 / -1;
    grid-auto-flow: column;
    grid-auto-columns: max-content;
    overflow-x: auto;
  }

  .topbar,
  .filter-bar {
    grid-template-columns: 1fr;
  }

  .player-page {
    grid-template-columns: 1fr;
  }

  .watch-sidebar {
    position: static;
    max-height: none;
  }

  h1 {
    max-width: none;
  }
}

@media (max-width: 820px) {
  body {
    font-size: 16px;
  }

  .main-stage,
  .detail-panel,
  .assistant-panel,
  .admin-panel,
  .history-panel {
    padding: 16px;
  }

  .side-rail {
    padding: 14px;
  }

  .brand {
    min-height: 58px;
  }

  .brand-mark {
    width: 48px;
  }

  .search-console,
  .comment-form,
  .chat-form {
    grid-template-columns: 1fr;
  }

  .hero {
    min-height: 520px;
    background:
      linear-gradient(180deg, rgba(6, 6, 6, 0.12), rgba(6, 6, 6, 0.92) 62%),
      var(--hero-image) center / cover;
  }

  .hero-copy {
    width: 100%;
    align-content: end;
    padding: 22px;
  }

  .hero-copy h2 {
    font-size: clamp(42px, 13vw, 72px);
  }

  .movie-grid {
    grid-template-columns: repeat(2, minmax(0, 1fr));
    gap: 12px;
  }

  .movie-body {
    padding: 10px;
  }

  .movie-desc,
  .badge-line {
    display: none;
  }

  .detail-panel {
    grid-template-columns: 1fr;
    gap: 18px;
  }

  .detail-poster-wrap {
    position: static;
  }

  .detail-poster {
    width: min(48vw, 190px);
    border-radius: 22px;
  }

  .detail-info h2 {
    font-size: clamp(34px, 12vw, 58px);
  }

  .episode-grid,
  .form-grid {
    grid-template-columns: 1fr;
  }

  .player-page {
    padding: 0 0 18px;
  }

  .clean-player-frame {
    top: 0;
    border-radius: 0;
  }

  .watch-info,
  .watch-sidebar {
    margin-inline: 12px;
  }

  .watch-info h2 {
    font-size: 22px;
  }

  .history-item {
    grid-template-columns: 62px minmax(0, 1fr);
  }

  .history-item .compact {
    grid-column: 1 / -1;
  }
}

@media (max-width: 520px) {
  .topbar {
    margin-bottom: 18px;
  }

  h1 {
    font-size: 40px;
  }

  .filter-bar {
    padding: 10px;
    border-radius: 20px;
  }

  input,
  select,
  textarea {
    border-radius: 14px;
  }

  .hero-actions .primary-button,
  .hero-actions .secondary-button,
  .detail-actions .primary-button,
  .detail-actions .secondary-button,
  .detail-actions .ghost-button,
  .form-actions .primary-button,
  .form-actions .secondary-button,
  .form-actions .ghost-button,
  .modal-actions .primary-button,
  .modal-actions .secondary-button,
  .modal-actions .ghost-button {
    flex: 1 1 100%;
    width: 100%;
  }

  .movie-title {
    font-size: 16px;
  }

  .movie-kicker,
  .movie-stat {
    font-size: 11px;
  }

  .watch-episode-button {
    grid-template-columns: 96px minmax(0, 1fr);
  }

  .watch-episode-thumb {
    width: 96px;
  }
}

@media (hover: none) {
  .movie-card:hover,
  .movie-card:focus,
  .movie-card.focus-visible {
    transform: none;
  }
}

/* === tv.css === */
/* V HUB — Cinema UI, ưu tiên TV / remote / trình duyệt yếu. Không tải font bên ngoài. */
:root {
  --bg: #080e16; --bg-2: #0a121c;
  --panel: #101b29; --panel-solid: #101b29; --panel-2: #172638;
  --line: #293747; --text: #f5f7f9; --muted: #b4c1cf; --soft: #92a4b4;
  --accent: #65dec9; --accent-2: #f4c887; --good: #6de0a5;
  --focus: #fff0c2; --shadow: 0 8px 22px #0006;
  --rail-width: 255px; --radius: 16px;
}
:root[data-theme="amoled"] {
  --bg: #000; --bg-2: #060606; --panel: #101010; --panel-solid: #0c0c0c;
  --panel-2: #171717; --line: #313131; --text: #fff; --muted: #cacaca;
  --soft: #aaa; --accent: #7aead6; --accent-2: #f6d598; --focus: #fff;
}
html { scroll-behavior: auto; background: var(--bg); }
body {
  background: var(--bg);
  font-family: system-ui, -apple-system, "Segoe UI", Roboto, Arial, sans-serif;
  font-size: clamp(16px, 1vw, 20px);
  line-height: 1.5;
  text-rendering: optimizeSpeed;
}
h1, h2, h3, .brand strong { font-family: inherit; letter-spacing: -0.025em; }
h1 { font-size: clamp(30px, 3vw, 54px); line-height: 1.12; max-width: none; }
h2 { font-size: clamp(25px, 2vw, 36px); line-height: 1.17; }
h3 { font-size: clamp(19px, 1.4vw, 26px); }
.eyebrow { color: var(--accent-2); font-size: .73em; letter-spacing: .13em; }
.app-shell { grid-template-columns: var(--rail-width) minmax(0, 1fr); }
.side-rail {
  gap: 17px; padding: 24px 15px; background: #0d1723;
  border-right: 1px solid var(--line); backdrop-filter: none;
  overflow-y: auto; scrollbar-width: thin;
}
.brand { gap: 12px; min-height: 76px; padding: 10px; border-radius: 16px; }
.brand-symbol { width: 55px; height: 55px; flex: none; object-fit: contain; }
.brand strong { font-size: 1.33em; font-weight: 850; letter-spacing: -.04em; }
.brand small { font-size: .63em; color: var(--accent); letter-spacing: .16em; }
.nav-list { display: block; }
.nav-button-list { display: grid; gap: 4px; }
.nav-caption, .rail-caption {
  margin: 12px 10px 8px; color: var(--soft); font-size: .69em;
  font-weight: 800; letter-spacing: .15em; text-transform: uppercase;
}
.nav-button, .rail-button { min-height: 46px; padding: 8px 13px; border-radius: 11px; font-size: .88em; font-weight: 650; }
.nav-button { display: flex; width: 100%; justify-content: space-between; }
.nav-button.active { color: #06181a; background: var(--accent); border-color: transparent; }
.nav-button.active .nav-count { color: #06181a; }
.nav-button:hover:not(.active), .rail-button:hover { background: #203042; color: #fff; }
.nav-count {
  min-width: 25px; padding: 2px 6px; border-radius: 7px; background: #ffffff12;
  color: var(--soft); text-align: center; font-size: .8em; font-variant-numeric: tabular-nums;
}
.rail-actions { gap: 5px; border-top: 1px solid var(--line); padding-top: 12px; }
.rail-button { justify-content: flex-start; color: var(--muted); }
.remote-guide { margin: 8px 10px 0; font-size: .69em; line-height: 1.7; color: var(--soft); }
.main-stage { padding: 30px clamp(22px, 2.8vw, 58px) 72px; }
.topbar {
  grid-template-columns: minmax(220px, .82fr) minmax(300px, 1fr);
  gap: 25px; align-items: center; margin-bottom: 25px;
}
.topbar h1 { margin-top: 5px; }
.search-console { border-radius: 13px; background: var(--panel); box-shadow: none; padding: 6px; }
.search-console input { min-height: 48px; background: transparent; border: 0; }
input, select, textarea { background: var(--panel); border-color: var(--line); border-radius: 10px; color: var(--text); }
input::placeholder, textarea::placeholder { color: var(--soft); }
.primary-button, .secondary-button, .ghost-button, .player-control-button {
  min-height: 48px; border-radius: 10px; font-weight: 750;
}
.primary-button { background: var(--accent); color: #061a20; border-color: transparent; }
.primary-button:hover { background: #92f0e0; color: #061a20; }
.secondary-button { background: #1a2a38; border: 1px solid #34495a; color: var(--text); }
.ghost-button { background: transparent; border: 1px solid var(--line); color: var(--muted); }
.hero {
  min-height: clamp(325px, 30vw, 510px); margin-bottom: 28px;
  border-radius: 18px; border: 1px solid #304052; box-shadow: none;
  background: linear-gradient(90deg,#07111ff5 0%,#07111fe8 38%,#07111f55 100%), var(--hero-image) center 30% / cover;
}
.hero::before { display: none; }
.hero-copy { width: min(730px, 65%); min-height: inherit; gap: 12px; padding: clamp(27px, 4vw, 64px); }
.hero-copy h2 { max-width: 18ch; font-size: clamp(37px, 4.1vw, 72px); line-height: 1.1; }
.hero-copy p:not(.eyebrow) { max-width: 62ch; color: #d0dce7; font-size: clamp(15px, 1vw, 19px); line-height: 1.56; }
.hero-actions { margin-top: 8px; }
.badge { border-radius: 7px; background: #162638e8; color: #cfdae3; }
.filters-shell { margin: 0 0 27px; }
.filters-toggle {
  display: flex; justify-content: space-between; align-items: center; gap: 12px;
  min-height: 48px; width: 100%; padding: 8px 15px;
  border: 1px solid var(--line); border-radius: 11px; background: var(--panel);
  cursor: pointer; color: var(--text); font-size: .83em; font-weight: 750;
}
.filters-toggle::marker { color: var(--accent); }
.filters-toggle span { color: var(--soft); font-weight: 500; font-size: .9em; }
.filters-shell[open] .filters-toggle { border-color: var(--accent); border-radius: 11px 11px 0 0; }
.filter-bar {
  grid-template-columns: repeat(3, minmax(0,1fr)); gap: 12px; margin: 0;
  padding: 16px; border: 1px solid var(--line); border-top: 0;
  background: var(--panel); border-radius: 0 0 11px 11px;
}
.filter-bar label { min-width: 0; }
.filter-bar select { min-height: 46px; font-size: .86em; }
.section-heading { align-items: end; margin-bottom: 15px; gap: 12px; }
.shelf { margin-bottom: 32px; }
.movie-grid { grid-template-columns: repeat(auto-fill, minmax(185px,1fr)); gap: 16px; }
.movie-row { grid-auto-columns: minmax(190px,230px); gap: 16px; padding: 5px 4px 16px; }
.movie-row, .season-tabs, .watch-episode-list { scrollbar-width: thin; scrollbar-color: #34495a transparent; }
.movie-card {
  border-radius: 12px; background: var(--panel); border-color: #29384a;
  box-shadow: none; transition: border-color .12s ease, background .12s ease;
  transform: none;
}
.movie-card:hover, .movie-card:focus, .movie-card.focus-visible {
  transform: none; box-shadow: 0 0 0 2px var(--focus); border-color: var(--focus);
}
.poster-wrap { background: #172332; }
.poster { transform: none; transition: none; }
.movie-card:hover .poster, .movie-card:focus .poster { transform: none; filter: none; }
.poster-glow { display: none; }
.movie-body { padding: 13px; gap: 6px; }
.movie-title { font-size: 1em; line-height: 1.36; font-weight: 750; }
.movie-desc { color: var(--muted); line-height: 1.45; }
.movie-stat { color: var(--soft); }
.hover-cta { color: var(--accent); font-weight: 800; }
.continue-card { border-radius: 12px; box-shadow: none; background: var(--panel); }
.detail-view { background: #08111beF; }
.detail-backdrop { filter: none; transform: none; opacity: .09; }
.detail-panel { gap: clamp(24px,3vw,52px); padding: clamp(24px,3vw,60px); }
.detail-poster { border-radius: 15px; box-shadow: none; }
.detail-info h2 { font-size: clamp(32px,3vw,56px); }
.watch-hint {
  border-radius: 10px; background: #142334; border: 1px solid var(--line);
  color: var(--muted); padding: 12px 15px; font-size: .78em;
}
.season-tabs { flex-wrap: nowrap; gap: 9px; }
.season-button, .episode-button { border-radius: 10px; background: #142434; border-color: var(--line); }
.season-button { font-weight: 750; min-height: 51px; }
.season-button.active { color: #071b20; background: var(--accent); border-color: var(--accent); }
.episode-grid { grid-template-columns: repeat(auto-fill,minmax(155px,1fr)); gap: 9px; }
.episode-button { min-height: 70px; }
.episode-button.current { background: #223e47; border-color: var(--accent); }
.player-view { background: #050a10; }
.player-page { width: 100%; grid-template-columns: minmax(0,1fr) minmax(255px,330px); gap: 18px; }
.clean-player-frame { border-radius: 12px; box-shadow: none; }
.player-control-button { background: #06101dcc; border: 1px solid #b3cad0; color: #fff; backdrop-filter: none; }
.player-view.controls-hidden .player-controls:focus-within { opacity: 1; pointer-events: auto; transform: none; }
.watch-info { border-bottom: 1px solid var(--line); }
.watch-sidebar { border-radius: 12px; background: var(--panel); border-color: var(--line); }
.watch-episode-button { min-height: 70px; border-radius: 9px; }
.watch-episode-thumb { background: #203449; }
.assistant-panel, .admin-panel, .history-panel { background: #0d1927; box-shadow: -10px 0 35px #0008; backdrop-filter: none; animation: none; }
.modal-card { background: var(--panel); border-color: var(--line); box-shadow: none; }
.toast { border-radius: 12px; box-shadow: none; }
/* Remote/keyboard: visible focus on every actionable surface, not hover-dependent. */
:where(button, input, select, textarea, summary, a):focus-visible,
button:focus, .filters-toggle:focus {
  outline: 3px solid var(--focus) !important; outline-offset: 3px;
}
.movie-card:focus, .nav-button:focus, .season-button:focus, .episode-button:focus {
  outline: 3px solid var(--focus) !important; outline-offset: 2px;
}
button:disabled { opacity: .5; cursor: not-allowed; }
body.tv-remote-mode .remote-guide { color: #cfdded; }
body.tv-remote-mode :where(button, summary, input, select):focus {
  outline: 4px solid var(--focus) !important; outline-offset: 3px;
}
@media (min-width: 1500px) {
  .movie-grid { grid-template-columns: repeat(auto-fill,minmax(215px,1fr)); gap: 19px; }
  .movie-row { grid-auto-columns: minmax(215px,252px); }
  .nav-button, .rail-button { min-height: 53px; font-size: .9em; }
  .hero { min-height: min(45vh,540px); }
  .episode-button { min-height: 84px; }
}
@media (max-width: 1180px) {
  .app-shell { grid-template-columns: 1fr; }
  .side-rail { position: static; display: flex; flex-direction: column; gap: 11px; height: auto; padding: 12px 18px; overflow: visible; border-right: 0; border-bottom: 1px solid var(--line); }
  .brand { width: auto; min-height: 57px; align-self: flex-start; }
  .brand-symbol { height: 44px; width: 44px; }
  .nav-list { display: block; width: 100%; overflow-x: auto; scrollbar-width: thin; }
  .nav-button-list { display: flex; gap: 8px; width: max-content; padding: 3px; }
  .nav-button { width: auto; min-width: max-content; gap: 10px; min-height: 45px; }
  .nav-caption { display: none; }
  .rail-actions { display: flex; flex-wrap: wrap; gap: 5px; border: 0; padding: 0; }
  .rail-button { min-height: 42px; width: auto; font-size: .8em; padding: 6px 11px; }
  .remote-guide { display: none; }
  .topbar { grid-template-columns: minmax(0,1fr) minmax(240px,1.1fr); }
  .main-stage { padding: 25px 20px 50px; }
  .player-page { grid-template-columns: minmax(0,1fr) minmax(220px,290px); }
}
@media (max-width: 820px) {
  body { font-size: 15px; }
  .topbar { grid-template-columns: 1fr; gap: 14px; margin-bottom: 19px; }
  .search-console { grid-template-columns: minmax(0,1fr) auto; }
  .hero { min-height: 400px; border-radius: 14px; background: linear-gradient(180deg,#06101c22 2%,#07111fe9 64%),var(--hero-image) center / cover; }
  .hero-copy { width: 100%; gap: 10px; padding: 23px; }
  .hero-copy h2 { font-size: clamp(31px,8vw,49px); }
  .hero-copy p:not(.eyebrow) { font-size: 14px; display: -webkit-box; -webkit-line-clamp: 3; -webkit-box-orient: vertical; overflow: hidden; }
  .filter-bar { grid-template-columns: repeat(2,minmax(0,1fr)); gap: 9px; }
  .movie-grid { grid-template-columns: repeat(2,minmax(0,1fr)); gap: 11px; }
  .movie-row { grid-auto-columns: minmax(155px,195px); }
  .movie-body { padding: 10px; }
  .movie-desc { display: none; }
  .detail-panel { grid-template-columns: 1fr; padding: 18px; }
  .detail-poster-wrap { position: static; }
  .detail-poster { width: min(45vw,180px); border-radius: 12px; }
  .episode-grid { grid-template-columns: repeat(2,minmax(0,1fr)); }
  .player-page { grid-template-columns: 1fr; padding: 0 0 24px; }
  .clean-player-frame { border-radius: 0; top: 0; }
  .watch-sidebar { position: static; max-height: none; margin-inline: 12px; }
  .watch-info { margin-inline: 12px; }
}
@media (max-width: 420px) {
  .filter-bar { grid-template-columns: 1fr; }
  .hero { min-height: 430px; }
  .hero-actions { gap: 8px; }
  .hero-actions button { flex: 1 1 45%; }
}
@media (prefers-reduced-motion: reduce), (hover: none) {
  *, *::before, *::after { animation: none !important; transition-duration: .01ms !important; }
}

/* Render mỗi lượt tối đa 48 tập: nhanh trên TV cũ, có nút lật trang và chọn phần. */
.episode-pages { display: flex; align-items: center; justify-content: space-between; gap: 10px; padding: 8px 0 15px; }
.episode-pages span { color: var(--muted); font-size: .84em; font-variant-numeric: tabular-nums; text-align: center; }
.episode-pages button { flex: 0 0 auto; min-height: 42px; font-size: .82em; }
.player-season-label { display: grid; gap: 7px; margin: 12px 0 8px; color: var(--muted); font-size: .82em; }
.player-season-label select { min-height: 44px; font-size: 1em; font-weight: 750; color: var(--text); }
.player-episode-pages { gap: 5px; }
.player-episode-pages button { padding: 6px 10px; }
@media (max-width: 420px) { .episode-pages button { font-size: .75em; padding: 8px 9px; } }

/* === responsive.css === */
/* V HUB Cinema · Responsive pass 2026. CSS only, no frameworks or external fonts. */
:root {
  --touch-min: 44px;
}
html, body { max-width: 100%; }
img { color: var(--muted); }
button, select, input, textarea { font-family: inherit; }
button, .movie-card, .season-button, .episode-button { -webkit-tap-highlight-color: transparent; }
:where(.movie-grid,.movie-row,.detail-info,.detail-panel,.player-page,.watch-column,.watch-sidebar) { min-width: 0; }
:where(.movie-title,.watch-episode-copy strong,.season-card-title) { overflow-wrap: break-word; }
:where(.movie-row,.nav-list,.season-tabs) { overscroll-behavior-inline: contain; }
.movie-card { content-visibility: auto; contain-intrinsic-size: auto 330px; }
.movie-card:focus-visible { content-visibility: visible; }
img.poster { background: #122434; }
.detail-poster { background: #122434; }

/* Distinct season chooser with accessible language/version information. */
.season-picker {
  clear: both;
  margin: clamp(22px,2.4vw,36px) 0 18px;
  padding: clamp(14px,1.7vw,22px);
  border: 1px solid var(--line);
  border-radius: 16px;
  background: #102030;
}
.season-picker-header {
  display: flex; flex-wrap: wrap; align-items: flex-end; justify-content: space-between;
  gap: 10px; margin-bottom: 6px;
}
.season-picker-header h3 { font-size: clamp(21px,1.65vw,28px); line-height: 1.25; }
.season-picker .eyebrow { margin-bottom: 4px; }
.season-count {
  padding: 5px 10px; border-radius: 8px; border: 1px solid #345166;
  color: var(--accent); font-size: .78em; font-weight: 750;
}
.season-picker-help { margin: 5px 0 13px; font-size: .85em; line-height: 1.5; color: var(--muted); }
.season-quick { display: grid; gap: 7px; margin: 0 0 14px; max-width: 720px; font-size: .8em; color: var(--muted); font-weight: 750; }
.season-quick select {
  width: 100%; min-height: 48px; padding: 8px 36px 8px 13px;
  background: #0c1a29; border: 1px solid #446073;
  border-radius: 9px; font-size: 1.09em; color: var(--text);
  white-space: normal; text-overflow: ellipsis;
}
.season-tabs {
  display: grid; grid-template-columns: repeat(3, minmax(0,1fr));
  gap: 10px; overflow: visible; padding: 3px 3px 5px;
}
.season-button.season-card {
  display: flex; flex-direction: column; align-items: stretch; justify-content: flex-start;
  min-height: 128px; width: 100%; padding: 13px 14px;
  border: 1px solid #355065; border-radius: 11px;
  background: #13283a; color: var(--text);
  text-align: left; white-space: normal;
  box-shadow: none; gap: 7px; transition: border-color .1s ease, background .1s ease;
}
.season-button.season-card.active {
  border-color: var(--accent); color: var(--text);
  background: #1b3b45; box-shadow: inset 0 0 0 1px var(--accent);
}
.season-button.season-card:hover { border-color: var(--accent); background: #1a3444; }
.season-button.season-card.active:hover { background: #1b3b45; }
.season-card-top, .season-card-bottom {
  display: flex; align-items: center; justify-content: space-between;
  flex-wrap: wrap; gap: 5px 8px;
  width: 100%;
}
.season-index {
  color: #aec8d8; font-size: .7em; font-weight: 800;
  letter-spacing: .08em; text-transform: uppercase;
}
.season-kind {
  display: inline-block;
  padding: 2px 8px; border: 1px solid #4c6372;
  border-radius: 5px; color: #f4d59b; font-size: .67em; font-weight: 850;
}
.season-button.active .season-kind { border-color: #80dacc; color: #b6fff1; }
.season-card-title {
  display: block; margin: 0; font-size: clamp(.9em,1vw,1.1em);
  line-height: 1.34; font-weight: 850;
}
.season-card-bottom { margin-top: auto; color: #b9cada; font-size: .74em; }
.season-card-bottom strong { color: var(--accent); white-space: nowrap; }
.season-selected-info {
  margin: 11px 0 0; padding: 9px 12px; background: #19303e;
  border-radius: 8px; font-size: .84em; color: #d0e4ec;
}
.episode-section { margin: 21px 0 30px; scroll-margin-top: 24px; }
.episode-section-header {
  display: flex; flex-wrap: wrap; align-items: flex-end;
  justify-content: space-between; gap: 12px; margin: 0 0 14px;
}
.episode-section-header h3 { font-size: clamp(20px,1.6vw,28px); line-height: 1.32; }
.episode-section-header .eyebrow { margin-bottom: 5px; }
.episode-jump { display: flex; align-items: center; flex-wrap: wrap; gap: 6px; margin: 0; }
.episode-jump label { color: var(--muted); font-size: .82em; font-weight: 750; margin-right: 3px; }
.episode-jump input {
  width: 98px; min-height: 43px; padding: 0 10px;
  background: #0b1a28; border: 1px solid #3e566a; font-variant-numeric: tabular-nums;
}
.episode-jump button { min-height: 43px; padding: 7px 13px; }
.episode-pages {
  flex-wrap: wrap; justify-content: space-between;
  padding: 10px; border: 1px solid var(--line);
  border-radius: 10px; background: #112131; margin: 0 0 12px;
}
.episode-page-label { display: flex; align-items: center; gap: 6px; color: var(--muted); font-size: .8em; }
.episode-page-label select {
  min-height: 42px; width: auto; min-width: 132px;
  max-width: 200px; padding: 5px 7px; border-radius: 8px;
  font-size: 1em; font-weight: 700;
}
.episode-pages button { min-height: 42px; }
.episode-pages > span { white-space: nowrap; }
.episode-grid { grid-template-columns: repeat(auto-fill,minmax(136px,1fr)); gap: 9px; }
.episode-button {
  min-height: 77px; padding: 11px 13px;
  background: #132536; text-align: left;
}
.episode-button strong { font-size: .96em; }
.episode-button small { font-size: .75em; }
.episode-button.current { box-shadow: inset 0 0 0 1px var(--accent); }
.player-episode-pages { padding: 7px; gap: 5px; }
.player-page-label { flex: 1 1 auto; justify-content: center; }
.player-page-label select { min-width: 90px; max-width: 150px; }
.watch-episode-list { scroll-margin-top: 8px; }
.watch-episode-button { scroll-margin-top: 12px; }
.watch-episode-button.current { border-color: var(--accent); background: #1b3841; }
.detail-view .close-button { min-height: 46px; min-width: 46px; }
:root[data-theme="amoled"] .season-picker,
:root[data-theme="amoled"] .episode-pages,
:root[data-theme="amoled"] .season-selected-info,
:root[data-theme="amoled"] .season-button.season-card { background: #121212; }
:root[data-theme="amoled"] .season-button.season-card.active { background: #1a3430; }

/* Desktop and laptop ~1024-1440px: balanced main grid. */
@media (min-width: 1181px) and (max-width: 1500px) {
  :root { --rail-width: 235px; }
  .main-stage { padding: 25px clamp(22px,2.3vw,40px) 55px; }
  .movie-grid { grid-template-columns: repeat(auto-fill,minmax(155px,1fr)); gap: 13px; }
  .movie-row { grid-auto-columns: minmax(175px,215px); }
  .hero { min-height: clamp(310px,31vw,445px); }
  .hero-copy { width: 72%; padding: 30px; }
  .detail-panel { grid-template-columns: minmax(180px,.27fr) minmax(0,1fr); gap: 27px; padding: 36px 30px; }
  .detail-info h2 { font-size: clamp(30px,2.8vw,47px); }
  .season-tabs { grid-template-columns: repeat(2,minmax(0,1fr)); }
}
@media (min-width: 821px) and (max-width: 1180px) {
  .side-rail { padding: 12px 22px; }
  .main-stage { padding: 25px clamp(20px,3vw,38px); }
  .topbar { grid-template-columns: minmax(0,.85fr) minmax(0,1fr); }
  .hero { min-height: clamp(300px,36vw,420px); }
  .hero-copy { width: 72%; padding: 30px; }
  .hero-copy h2 { font-size: clamp(32px,4.1vw,60px); }
  .filter-bar { grid-template-columns: repeat(3,minmax(0,1fr)); }
  .movie-grid { grid-template-columns: repeat(auto-fill,minmax(165px,1fr)); }
  .detail-panel { grid-template-columns: minmax(175px,.3fr) minmax(0,1fr); padding: 34px; gap: 26px; }
  .detail-poster { width: 100%; }
  .detail-info h2 { font-size: clamp(28px,3vw,48px); }
  .season-tabs { grid-template-columns: repeat(2,minmax(0,1fr)); }
  .season-button.season-card { min-height: 120px; }
  .episode-grid { grid-template-columns: repeat(4,minmax(0,1fr)); }
  .player-page { grid-template-columns: minmax(0,1fr) minmax(245px,32vw); }
}
/* Tablet portrait, landscape phones and small laptops. */
@media (min-width: 641px) and (max-width: 820px) {
  .side-rail { padding: 14px 18px; }
  .main-stage { padding: 24px 22px 52px; }
  .topbar { grid-template-columns: 1fr; }
  .topbar h1 { font-size: 35px; }
  .filter-bar { grid-template-columns: repeat(2,minmax(0,1fr)); }
  .hero { min-height: 350px; }
  .movie-grid { grid-template-columns: repeat(3,minmax(0,1fr)); }
  .detail-panel { display: grid; grid-template-columns: 180px minmax(0,1fr); gap: 20px; padding: 28px 22px; }
  .detail-poster-wrap { position: static; }
  .detail-poster { width: 100%; }
  .detail-info h2 { font-size: 32px; }
  .season-picker { padding: 15px; }
  .season-tabs { grid-template-columns: repeat(2,minmax(0,1fr)); }
  .episode-grid { grid-template-columns: repeat(3,minmax(0,1fr)); }
  .episode-pages { justify-content: center; }
  .player-page { grid-template-columns: 1fr; }
  .watch-sidebar { max-height: none; }
}
/* Phone: compact top bar, readable titles and touch targets. */
@media (max-width: 640px) {
  body { font-size: 15px; }
  .side-rail { padding: 10px 12px 8px; gap: 8px; }
  .brand { min-height: 46px; padding: 4px 6px; }
  .brand strong { font-size: 1.15em; }
  .brand small { font-size: .56em; }
  .brand-symbol { width: 41px; height: 41px; }
  .nav-list { margin: 0 -3px; padding-bottom: 2px; }
  .nav-button-list { gap: 6px; }
  .nav-button { min-height: 42px; padding: 7px 11px; font-size: .82em; }
  .rail-actions { flex-wrap: nowrap; overflow-x: auto; max-width: calc(100vw - 24px); padding-bottom: 5px; gap: 6px; scrollbar-width: thin; }
  .rail-caption { display: none; }
  .rail-button { flex: 0 0 auto; min-height: 39px; padding: 7px 10px; white-space: nowrap; font-size: .77em; }
  .main-stage { padding: 16px 12px 48px; }
  .topbar { grid-template-columns: 1fr; gap: 12px; margin-bottom: 16px; }
  .topbar .eyebrow { margin-bottom: 2px; }
  .topbar h1 { font-size: clamp(28px,7.4vw,38px); }
  .search-console { grid-template-columns: minmax(0,1fr) auto; padding: 4px; gap: 4px; border-radius: 11px; }
  .search-console input { min-width: 0; min-height: 43px; padding: 0 9px; font-size: 14px; }
  .search-console button { min-height: 43px; padding: 0 10px; font-size: 13px; }
  .hero { min-height: 340px; margin-bottom: 16px; border-radius: 12px; }
  .hero-copy { padding: 20px; gap: 8px; }
  .hero-copy h2 { font-size: clamp(29px,8vw,42px); max-width: 22ch; }
  .hero-copy p:not(.eyebrow) { -webkit-line-clamp: 2; line-height: 1.5; }
  .hero .badge-line { display: flex; overflow: hidden; white-space: nowrap; max-height: 32px; }
  .hero-actions { gap: 7px; margin-top: 5px; }
  .hero-actions button { min-height: 44px; padding: 8px 12px; }
  .filters-shell { margin-bottom: 16px; }
  .filters-toggle { min-height: 43px; padding: 8px 11px; }
  .filters-toggle span { display: none; }
  .filter-bar { padding: 10px; gap: 9px; grid-template-columns: repeat(2,minmax(0,1fr)); }
  .filter-bar label { min-width: 0; font-size: .85em; }
  .filter-bar select { padding-inline: 8px; font-size: .9em; }
  .section-heading { margin-bottom: 10px; }
  .section-heading h2 { font-size: clamp(21px,5.5vw,27px); }
  .shelf { margin-bottom: 24px; }
  .movie-grid { grid-template-columns: repeat(2,minmax(0,1fr)); gap: 9px; }
  .movie-row { grid-auto-columns: minmax(142px,42vw); gap: 10px; }
  .movie-card { border-radius: 9px; }
  .movie-title { font-size: .93em; }
  .movie-body { padding: 9px; gap: 5px; }
  .movie-stat { font-size: .76em; }
  .movie-kicker { font-size: .72em; }
  .hover-cta { font-size: .79em; }
  .continue-card { min-width: 0; }
  .detail-view { overscroll-behavior-y: contain; }
  .detail-panel { display: grid; grid-template-columns: 1fr; min-height: auto; padding: 56px 14px 35px; gap: 11px; }
  .close-button { top: max(10px,env(safe-area-inset-top)); right: 12px; width: 43px; height: 43px; }
  .detail-poster-wrap { position: static; }
  .detail-poster { width: min(32vw,135px); border-radius: 9px; }
  .detail-info h2 { font-size: clamp(27px,7vw,39px); line-height: 1.15; }
  .detail-info > p:not(.eyebrow):not(.original-title) { font-size: .94em; line-height: 1.55; }
  .detail-actions { gap: 7px; }
  .detail-actions button { flex: 1 1 auto; min-height: 44px; padding-inline: 10px; }
  .watch-hint { padding: 9px 11px; font-size: .78em; }
  .season-picker { margin: 20px -4px 16px; padding: 14px 10px; border-radius: 12px; }
  .season-picker-header h3 { font-size: 22px; }
  .season-picker-help { margin-bottom: 10px; font-size: .82em; }
  .season-quick select { min-height: 48px; }
  .season-tabs {
    grid-template-columns: none; grid-auto-flow: column;
    grid-auto-columns: minmax(224px,77vw);
    gap: 9px; overflow-x: auto; padding: 4px 3px 11px;
    scroll-snap-type: x proximity; scrollbar-width: thin;
  }
  .season-button.season-card { scroll-snap-align: start; min-height: 122px; }
  .season-selected-info { padding: 9px 10px; font-size: .8em; }
  .episode-section { margin: 19px 0 24px; }
  .episode-section-header { align-items: stretch; }
  .episode-section-header h3 { font-size: 21px; }
  .episode-jump { width: 100%; justify-content: flex-end; }
  .episode-jump input { flex: 0 1 110px; }
  .episode-pages { justify-content: space-between; gap: 7px; padding: 9px; }
  .episode-pages button { padding: 7px 10px; font-size: .79em; min-height: 42px; }
  .episode-page-label { order: -1; justify-content: center; width: 100%; }
  .episode-page-label select { width: min(245px,70%); max-width: unset; }
  .episode-pages > span { font-size: .8em; }
  .episode-grid { grid-template-columns: repeat(2,minmax(0,1fr)); gap: 8px; }
  .episode-button { min-height: 69px; padding: 11px 10px; }
  .player-page { display: block; padding: 0 0 20px; }
  .watch-column { display: block; }
  .clean-player-frame {
    position: sticky; top: 0; z-index: 4; border-radius: 0;
    width: 100%; box-shadow: 0 4px 18px #000a;
  }
  .player-controls { top: 7px; right: 7px; gap: 4px; }
  .player-control-button { min-height: 40px; padding: 5px 9px; font-size: .74em; border-radius: 7px; }
  .watch-info { margin: 0; padding: 16px 13px 13px; }
  .watch-info h2 { font-size: 21px; }
  .watch-actions { gap: 7px; }
  .watch-actions button { min-height: 44px; padding: 7px 11px; }
  .watch-sidebar { margin: 14px 10px; padding: 12px; }
  .player-season-label select { min-height: 48px; }
  .player-episode-pages { padding: 6px; }
  .player-episode-pages .episode-page-label { width: auto; flex: 1 0 100%; }
  .player-episode-pages .episode-page-label select { max-width: 180px; }
  .assistant-panel, .admin-panel, .history-panel {
    width: 100vw; max-width: 100vw;
    padding: max(14px,env(safe-area-inset-top)) 13px max(16px,env(safe-area-inset-bottom));
  }
  .form-grid { grid-template-columns: 1fr; }
}
/* Very small phones: controls must never overflow viewport. */
@media (max-width: 370px) {
  .search-console input { font-size: 12px; }
  .search-console button { font-size: 12px; padding: 0 7px; }
  .movie-grid { gap: 7px; }
  .movie-body { padding: 7px; }
  .episode-jump { justify-content: flex-start; }
  .episode-pages button { font-size: .72em; padding: 6px 8px; }
  .player-control-button { font-size: .67em; padding: 4px 7px; }
}
/* Landscape phone and small tablets: use height efficiently. */
@media (max-height: 500px) and (orientation: landscape) and (max-width: 950px) {
  .hero { min-height: 220px; }
  .detail-panel { min-height: auto; }
  .clean-player-frame { position: static; width: min(100%,850px); }
  .player-page { padding: 0 8px 20px; }
}
/* Never animate remote focus or force smooth scrolling on TV / low-power devices. */
@media (prefers-reduced-motion: reduce), (hover: none) {
  .season-card, .movie-card { transition: none !important; }
  .season-tabs { scroll-snap-type: none; }
}

/* === streaming.css === */
/* V HUB · Streaming layout v5 — Netflix-inspired discovery, YouTube-style watch.
   Original identity & components; works without frameworks, fonts or images shipped in CSS. */
:root {
  color-scheme: dark;
  --bg: #091522;
  --bg-2: #08121c;
  --panel: #142334;
  --panel-solid: #111f2e;
  --panel-2: #203245;
  --line: #2f4053;
  --text: #f5f5f5;
  --muted: #c5c5c5;
  --soft: #929292;
  --accent: #65dec9;
  --accent-2: #d8fff6;
  --focus: #fff;
  --shadow: 0 12px 28px rgba(0,0,0,.4);
}
:root[data-theme="amoled"] {
  --bg: #000; --bg-2: #060e17; --panel: #0e1a27;
  --panel-solid: #0b1724; --panel-2: #162637;
  --line: #324a5b; --text: #fff; --muted: #c7c7c7; --soft: #979797;
  --accent: #73e7d4; --accent-2: #e3fff9; --focus: #fff;
}
html { background: var(--bg); }
body {
  color: var(--text);
  background: var(--bg);
  font-family: system-ui,-apple-system,"Segoe UI",Roboto,Arial,sans-serif;
  font-size: 16px;
  line-height: 1.48;
}
.app-shell { display: block; min-height: 100vh; }
.side-rail {
  position: sticky; top: 0; z-index: 25;
  display: flex; align-items: center; flex-wrap: nowrap;
  width: 100%; height: 74px; min-height: 74px; gap: 18px;
  padding: 10px clamp(16px,3.7vw,64px);
  border: 0; border-bottom: 1px solid #ffffff12;
  background: rgba(9,24,37,.97);
  box-shadow: none; overflow: visible;
}
.brand {
  display: flex; align-items: center; flex: 0 0 auto; width: auto;
  min-height: 53px; padding: 2px; border-radius: 8px;
}
.brand-symbol { height: 45px; width: 45px; }
.brand strong {
  font-size: 1.18rem; font-weight: 900; letter-spacing: .035em;
  white-space: nowrap;
}
.brand small { display: block; color: #b5b5b5; font-size: .55rem; letter-spacing: .13em; }
.nav-list { display: block; flex: 1 1 auto; min-width: 0; overflow-x: auto; scrollbar-width: none; }
.nav-list::-webkit-scrollbar,.rail-actions::-webkit-scrollbar { display: none; }
.nav-caption,.rail-caption,.remote-guide { display: none; }
.nav-button-list {
  display: flex; flex-direction: row; align-items: center;
  width: max-content; gap: clamp(2px,.55vw,10px); padding: 0;
}
.nav-button {
  display: inline-flex; width: auto; min-width: max-content; min-height: 40px;
  justify-content: center; padding: 7px 10px;
  border: 0; border-radius: 5px; color: #c9c9c9;
  background: transparent; font-size: .83rem; font-weight: 650;
  transition: color .12s ease,background-color .12s ease;
}
.nav-button:hover:not(.active) { background: #ffffff12; color: #fff; }
.nav-button.active,.nav-button.active:hover {
  color: #fff; background: #ffffff19; box-shadow: inset 0 -3px 0 var(--accent);
}
.nav-count { display: none; }
.rail-actions {
  display: flex; align-items: center; flex: 0 0 auto; gap: 5px;
  min-width: 0; width: auto; padding: 0; border: 0; overflow: visible;
}
.rail-button {
  width: auto; min-height: 39px; padding: 7px 10px;
  border-radius: 6px; color: #e0e0e0; background: transparent;
  white-space: nowrap; font-size: .78rem; font-weight: 650;
}
.rail-button:hover { color: #fff; background: #294252; }
.main-stage {
  max-width: none; padding: 20px clamp(16px,4vw,74px) 90px;
  overflow: hidden;
}
.topbar {
  display: flex; justify-content: space-between; align-items: center;
  gap: clamp(18px,4vw,44px); margin-bottom: 17px;
}
.topbar > div:first-child { min-width: 0; }
.topbar .eyebrow { margin: 0 0 5px; color: #cfcfcf; font-size: .65rem; }
.topbar h1 {
  font-size: clamp(24px,2.6vw,42px); font-weight: 820;
  line-height: 1.12; letter-spacing: -.04em;
}
.search-console {
  display: grid; grid-template-columns: minmax(0,1fr) auto;
  width: min(480px,43%); flex: 0 1 480px; min-width: 0;
  gap: 5px; padding: 4px;
  border: 1px solid #ffffff3a; border-radius: 6px;
  background: #192d3e; box-shadow: none;
}
.search-console input {
  min-height: 42px; min-width: 0; border: none; border-radius: 3px;
  background: transparent; color: #fff;
}
.search-console input::placeholder { color: #a6a6a6; }
.primary-button {
  border: 0; border-radius: 6px;
  background: var(--accent); color: #09252c; font-weight: 750;
}
.primary-button:hover { background: #92f0e0; color: #09252c; }
.secondary-button {
  border: 0; border-radius: 6px;
  background: #ffffffdf; color: #0b1723; font-weight: 750;
}
.secondary-button:hover { background: #fff; color: #0b1723; }
.ghost-button {
  border: 1px solid #ffffff40; border-radius: 6px;
  background: #1d3042; color: #fff;
}
.ghost-button:hover { background: #2b4253; color: #fff; }
.shelf-more {
  display: inline-flex; align-items: center; gap: 8px;
  padding: 5px 8px; min-height: 36px;
  border: 0; border-radius: 5px;
  background: transparent; color: #d1d1d1; font-weight: 680;
  cursor: pointer; white-space: nowrap; font-size: .81rem;
}
.shelf-more span { color: var(--accent); font-size: 1.6rem; line-height: .65; }
.shelf-more:hover { background: #1d3042; color: #fff; }
.hero {
  position: relative; isolation: isolate;
  min-height: clamp(385px,37vw,610px);
  display: flex; align-items: stretch;
  margin: 0 0 7px; border: 0; border-radius: 6px;
  background:
    linear-gradient(90deg,#06111c 5%,#06111cef 31%,#06111c78 65%,#06111c50),
    linear-gradient(0deg,#091522 0%,transparent 26%),
    var(--hero-image) 80% 33% / cover no-repeat;
  box-shadow: none; overflow: hidden;
}
.hero::before { display: none; }
.hero::after {
  content:""; position:absolute; inset:auto 0 0; height:24%; z-index:-1;
  background: linear-gradient(0deg,var(--bg),transparent); pointer-events:none;
}
.hero-art {
  position:absolute; z-index:-1; top:4%; right:8%;
  height:95%; width: min(31vw,380px); display:flex;
  align-items:center; justify-content:center; pointer-events:none;
  opacity:.96;
}
.hero-art img {
  width: auto; max-width: 100%; max-height: 100%;
  object-fit: contain; border-radius: 6px;
  -webkit-mask-image: linear-gradient(to bottom,#000 0%,#000 80%,transparent 100%);
  mask-image: linear-gradient(to bottom,#000 0%,#000 80%,transparent 100%);
  filter: drop-shadow(0 14px 28px #0009);
}
.hero-copy {
  position: relative; z-index:1;
  display: grid; gap: 16px; align-content:center;
  width: min(680px,62%); min-height: inherit;
  padding: clamp(30px,4.3vw,76px);
}
.hero-copy .eyebrow { font-size: .75rem; color: #8cf1e0; letter-spacing: .14em; }
.hero-copy h2 {
  font-size: clamp(39px,5.25vw,86px);
  font-weight: 900; line-height: .99; letter-spacing: -.045em;
  max-width: 15ch;
  text-shadow: 0 3px 22px #000b;
}
.hero-copy p:not(.eyebrow) {
  display: -webkit-box; -webkit-line-clamp: 3; -webkit-box-orient: vertical;
  overflow: hidden; max-width: 56ch;
  font-size: clamp(14px,1.1vw,18px); line-height: 1.57;
  color: #f1f1f1; text-shadow:0 1px 8px #000;
}
.hero-copy .badge-line { display:flex; flex-wrap:wrap; gap: 6px; }
.hero-copy .badge {
  background: #0008; color: #fff; border: 1px solid #fff4;
  border-radius: 4px; font-size: .69rem;
}
.hero-actions { margin-top: 4px; }
.hero-actions .primary-button,.hero-actions .secondary-button {
  min-height: 46px; padding: 11px 22px; font-size: .97rem; border-radius: 5px;
}
.hero-hint {
  margin: 0 0 22px; color: #a3a3a3; text-align:right;
  font-size: .72rem; font-weight: 520;
}
.filters-shell { margin: 0 0 28px; }
.filters-toggle {
  background: #142637; border: 1px solid #2b4253;
  min-height: 42px; font-size: .83rem;
}
.filters-shell[open] .filters-toggle { border-color: #a0a0a0; }
.filter-bar {
  background:#142637; border-color:#2b4253;
  grid-template-columns: repeat(3,minmax(0,1fr));
}
.filter-bar select { background: #25394a; color:#fff; }
.shelf { margin: 0 0 30px; }
.section-heading { margin:0 0 13px; }
.section-heading .eyebrow { font-size:.67rem; color:#a5a5a5; margin-bottom:4px; }
.section-heading h2 {
  font-size: clamp(20px,1.75vw,29px);
  font-weight: 810; letter-spacing: -.022em; line-height: 1.2;
}
.movie-row {
  display: grid; grid-auto-flow:column; grid-auto-columns: clamp(150px,14.2vw,236px);
  gap: clamp(10px,1.05vw,18px);
  overflow-x: auto; overscroll-behavior-x: contain;
  padding: 5px 4px 13px;
  scrollbar-width: thin; scrollbar-color: #456073 transparent;
  scroll-snap-type: x proximity;
}
.movie-row > * { scroll-snap-align: start; }
.movie-grid {
  display: grid; grid-template-columns: repeat(auto-fill,minmax(160px,1fr));
  gap: clamp(10px,1.1vw,19px);
}
.movie-card {
  display: flex; flex-direction: column; min-width: 0; border:0;
  border-radius: 6px; background: #172a3b; color:#fff;
  overflow: hidden; padding:0;
  box-shadow:none; transition: transform .16s ease,box-shadow .16s ease;
  content-visibility: auto; contain-intrinsic-size: auto 320px;
}
.movie-card:hover,.movie-card:focus {
  transform: translateY(-2px); border-color: transparent;
  box-shadow:0 8px 21px #000d,0 0 0 2px #fafafa;
}
.movie-card .poster-wrap { width:100%; background:#213649; overflow:hidden; }
.movie-card .poster { display:block; aspect-ratio:2/3; width:100%; object-fit:cover; }
.movie-card .poster-glow { display:none; }
.movie-card .movie-body { padding: 11px 12px 12px; gap: 5px; background:#16283a; }
.movie-kicker { color:#88e9d7; font-size:.7rem; font-weight:740; }
.movie-title { font-size:.91rem; font-weight:780; line-height:1.35; letter-spacing:-.01em; }
.movie-stat { color:#b9b9b9; font-size:.73rem; }
.movie-desc { display:none; }
.movie-card .badge-line { display:none; }
.movie-card .hover-cta { color:#8beedd; font-size:.75rem; }
.continue-card { overflow:hidden; border:0; background:#1b2f41; border-radius:6px; }
.continue-thumb { aspect-ratio:16/9; object-fit:cover; }
.continue-info { padding:10px 11px; }
.library-shelf { margin-top:8px; }
.result-count { color:#a4a4a4; }
/* Movie details: keep existing selection, align with dark streaming theme. */
.detail-view { background:#07111bf5; }
.detail-view .close-button {
  right: max(20px, calc(env(safe-area-inset-right) + 20px));
  background: rgba(13, 25, 39, 0.92);
  border-color: #416279;
}
.detail-view .close-button:hover { background: #1f394c; border-color: var(--accent); }
.detail-backdrop { opacity:.16; filter:blur(3px); }
.detail-panel { max-width: 1480px; margin:0 auto; }
.detail-poster { border-radius:8px; }
.detail-info .eyebrow { color:#8beedd; }
.detail-meta .badge { background:#213649; border:1px solid #456073; }
.season-picker,.episode-pages { background:#142637; border-color:#353535; }
.season-quick select,.episode-page-label select,.episode-jump input { background:#213649; border-color:#5b7385; }
.season-button.season-card {
  background:#192d3e; border-color:#425d70; color:#fff;
}
.season-button.season-card.active {
  background:#103a3d; border-color:var(--accent); color:#fff;
  box-shadow:inset 0 0 0 1px var(--accent);
}
.season-button.season-card:hover { background:#273f4f; }
.season-index,.season-card-bottom { color:#c3c3c3; }
.season-kind { color:#e5fffa; border-color:#316b66; }
.season-selected-info { background:#203244; color:#d7d7d7; }
.season-card-bottom strong { color:#8beedd; }
.episode-button { background:#1d3042; border-color:#414141; }
.episode-button.current { background:#123e42; border-color:var(--accent); box-shadow:inset 0 0 0 1px var(--accent); }
.episode-page-label,.episode-jump label { color:#c5c5c5; }
.episode-progress i { background:#65dec9; }
:root[data-theme="amoled"] .season-button.season-card.active { background:#102a2d; }
/* YouTube-style dark watch page, video and related episode list. */
.player-view {
  position: fixed; inset:0; z-index:90;
  background:#08121d; color:#fff; overflow:auto;
}
.player-page {
  display: grid;
  grid-template-columns: minmax(0,1fr) minmax(300px,360px);
  width: min(1830px,100%); min-height:100%;
  margin:0 auto; padding: 18px clamp(15px,2vw,36px) 44px;
  gap: clamp(16px,1.8vw,28px);
}
.watch-column { min-width:0; }
.clean-player-frame {
  position:relative; top: auto; width:100%; aspect-ratio:16/9;
  overflow:hidden; background:#000; border-radius:13px;
  box-shadow:none;
}
.player-controls { top: 13px; right:13px; gap:6px; }
.player-control-button {
  min-height:37px; border-radius:19px;
  background:rgba(4,15,23,.84); border:1px solid #ffffff4d;
  color:#fff; font-size:.8rem; font-weight:690;
}
.player-control-button:hover,.player-control-button:focus { background:#203244; }
.watch-info {
  display:block; padding: 18px 3px 20px; border:0;
}
.watch-info .eyebrow { margin:0 0 6px; color:#acacac; font-size:.67rem; }
.watch-info h2 { margin:0; font-size: clamp(21px,1.75vw,29px); font-weight:800; line-height:1.25; letter-spacing:-.018em; }
.watch-meta { margin: 6px 0 15px; color:#aaa; font-size:.88rem; line-height:1.5; }
.watch-channel {
  display:flex; align-items:center; gap:12px; flex-wrap:wrap;
  padding: 13px 0; border-top:1px solid #304657; border-bottom:1px solid #304657;
}
.watch-channel-avatar {
  width:48px; height:48px; border-radius:50%;
  object-fit:cover; background:#203245; flex:0 0 48px;
}
.watch-channel-copy { display:grid; gap:2px; min-width:0; flex:1 1 180px; }
.watch-channel-copy strong { color:#fff; font-size:.96rem; }
.watch-channel-copy span { color:#a8a8a8; font-size:.75rem; line-height:1.45; }
.watch-channel-actions { display:flex; flex-wrap:wrap; gap:8px; align-items:center; }
.watch-pill,.watch-actions button {
  display:inline-flex; align-items:center; justify-content:center; gap:6px;
  border:0; border-radius:22px; min-height:41px;
  padding:8px 15px; background:#203244; color:#f5f5f5;
  font-size:.83rem; font-weight:710; cursor:pointer;
}
.watch-pill:hover,.watch-actions button:hover { background:#2f4555; color:#fff; }
.watch-pill[aria-pressed="true"] { color:#fff; background:#1d514e; }
.watch-actions { display:flex; align-items:center; flex-wrap:wrap; gap:8px; margin-top:14px; }
.episode-toggle { display:none!important; }
.watch-sidebar {
  display:block; position:sticky; align-self:start; top:18px;
  min-width:0; max-height:calc(100vh - 36px);
  overflow:auto; padding:15px; border:1px solid #314859;
  border-radius:13px; background:#111f2e; box-shadow:none;
}
.watch-sidebar .section-heading { align-items:center; gap:6px; }
.watch-sidebar .section-heading h3 { font-size:1.08rem; }
.watch-sidebar .section-heading span { color:#999; font-size:.72rem; }
.player-season-label { color:#d1d1d1; font-size:.79rem; }
.player-season-label select { background:#213649; border:1px solid #425d70; color:#fff; }
.player-episode-pages { background:#192d3e; border-color:#314859; }
.watch-episode-list { gap:5px; }
.watch-episode-button {
  grid-template-columns: 68px minmax(0,1fr);
  min-height:69px; padding:7px; border:0; border-radius:8px;
  background:transparent; color:#fff;
}
.watch-episode-button:hover,.watch-episode-button:focus { background:#294252; }
.watch-episode-button.current {
  background:#1e3a44; border-color:transparent;
  box-shadow:inset 3px 0 0 var(--accent);
}
.watch-episode-thumb {
  display:grid; place-items:center;
  width:68px; height:47px; border-radius:6px;
  color:#e4e4e4; background:linear-gradient(140deg,#314859,#111f2e);
  font-weight:800; font-variant-numeric:tabular-nums;
}
.watch-episode-copy { min-width:0; }
.watch-episode-copy strong { color:#f0f0f0; font-size:.78rem; }
.watch-episode-copy span { color:#a2a2a2; font-size:.7rem; }
.player-view:fullscreen { background:#000; }
.player-view:fullscreen .player-page { padding:0; width:100%; height:100%; }
.player-view:fullscreen .clean-player-frame { border-radius:0; }
.player-view:fullscreen .watch-channel { display:none; }
.mobile-tabbar { display:none; }
/* Mid-sized laptop / tablet landscape */
@media (max-width: 1320px) {
  .side-rail { gap:12px; padding-inline:22px; }
  .brand strong { font-size:1.06rem; }
  .brand-symbol { width:39px; height:39px; }
  .nav-button { padding:6px 8px; font-size:.77rem; }
  .rail-button { padding:6px 8px; font-size:.74rem; }
  .player-page { grid-template-columns: minmax(0,1fr) 320px; }
}
@media (max-width: 1020px) {
  .side-rail { min-height:auto; height:auto; display:grid; grid-template-columns: auto minmax(0,1fr); grid-template-rows:auto auto; gap:6px 12px; padding:10px 19px; }
  .brand { grid-column:1; grid-row:1; }
  .rail-actions { grid-column:2; grid-row:1; justify-content:flex-end; }
  .nav-list { grid-column:1/-1; grid-row:2; width:100%; }
  .nav-button-list { gap:8px; padding:4px 0 2px; }
  .nav-button { min-height:39px; font-size:.8rem; }
  .main-stage { padding:18px 22px 70px; }
  .topbar { gap:15px; }
  .search-console { width:min(480px,48%); }
  .hero { min-height:410px; }
  .hero-copy { width:68%; padding:34px; }
  .hero-art { right:4%; width:35vw; }
  .hero-copy h2 { font-size: clamp(37px,5.5vw,64px); }
  .movie-row { grid-auto-columns: clamp(160px,21vw,220px); }
  .movie-grid { grid-template-columns:repeat(auto-fill,minmax(156px,1fr)); }
  .player-page { grid-template-columns:minmax(0,1fr); gap:12px; }
  .watch-sidebar { position:static; max-height:none; }
  .watch-episode-list { grid-template-columns: repeat(2,minmax(0,1fr)); gap:7px; }
}
@media (max-width: 767px) {
  .side-rail {
    display:grid; grid-template-columns:minmax(0,1fr) auto; grid-template-rows:auto auto;
    gap:6px 10px; padding:9px 14px 8px; min-height:96px;
    background:#091725f5;
  }
  .brand { grid-column:1; grid-row:1; min-height:39px; }
  .brand-symbol { width:35px; height:35px; }
  .brand strong { font-size:1.03rem; }
  .brand small { font-size:.49rem; }
  .rail-actions {
    grid-column:2; grid-row:1; display:flex; width:auto; max-width:none;
    overflow:hidden; gap:3px; border:0; padding:0;
  }
  .rail-button { min-height:36px; width:auto; font-size:.73rem; padding:6px 8px; }
  #assistantButton { display:inline-flex; }
  .nav-list { grid-column:1/-1; grid-row:2; width:100%; }
  .nav-button-list { gap:7px; }
  .nav-button {
    min-height:35px; padding:6px 11px;
    background:#203245; border-radius:17px; font-size:.72rem;
  }
  .nav-button.active { background:#fff; color:#08121c; box-shadow:none; }
  .nav-button.active:hover { color:#08121c; }
  .main-stage { padding:13px 12px calc(105px + env(safe-area-inset-bottom)); }
  .topbar { display:grid; grid-template-columns:1fr; gap:11px; margin-bottom:11px; }
  .topbar .eyebrow { display:none; }
  .topbar h1 { font-size:clamp(21px,6vw,29px); }
  .search-console { width:100%; min-height:47px; flex:auto; border-radius:7px; }
  .search-console input { font-size:14px; }
  .search-console button { font-size:13px; min-height:41px; padding:8px 11px; }
  .hero {
    min-height: min(115vw,475px); border-radius:8px; margin-bottom:5px;
    background:
      linear-gradient(0deg,#091522 0%,#081522e6 22%,#08152250 57%,#10101030 100%),
      var(--hero-image) 50% 22%/cover no-repeat;
  }
  .hero-art {
    top: 2%; right:3%; height:71%; width:70%; opacity:.7;
  }
  .hero-copy {
    width:100%; min-height:inherit; align-content:end;
    gap:9px; padding: 22px 19px 28px;
  }
  .hero-copy h2 { font-size:clamp(30px,8.3vw,47px); line-height:1.02; max-width:20ch; }
  .hero-copy .eyebrow { font-size:.64rem; }
  .hero-copy p:not(.eyebrow) { font-size:.83rem; -webkit-line-clamp:2; max-width:43ch; }
  .hero-copy .badge-line { display:none; }
  .hero-actions { gap:8px; margin-top:3px; }
  .hero-actions .primary-button,.hero-actions .secondary-button {
    min-height:44px; flex:1 1 43%; padding:10px 12px; font-size:.88rem;
  }
  .hero-hint { margin:3px 1px 20px; font-size:.64rem; text-align:center; }
  .filters-shell { margin:0 0 21px; }
  .filters-toggle { min-height:40px; font-size:.77rem; }
  .filter-bar { grid-template-columns:repeat(2,minmax(0,1fr)); gap:9px; }
  .shelf { margin:0 0 24px; }
  .section-heading { margin-bottom:10px; }
  .section-heading h2 { font-size:clamp(19px,5.3vw,24px); }
  .shelf-more { min-height:34px; font-size:.74rem; }
  .movie-row {
    grid-auto-columns: clamp(137px,39vw,193px);
    gap:10px; padding:3px 3px 12px;
  }
  .movie-grid { grid-template-columns: repeat(2,minmax(0,1fr)); gap:10px; }
  .movie-card .movie-body { padding:9px 10px; }
  .movie-card .movie-title { font-size:.84rem; }
  .movie-card .movie-kicker,.movie-card .movie-stat { font-size:.67rem; }
  .mobile-tabbar {
    display:grid; grid-template-columns:repeat(4,minmax(0,1fr));
    position:fixed; bottom:0; left:0; right:0; z-index:35;
    min-height: 62px; padding:7px 8px calc(8px + env(safe-area-inset-bottom));
    border-top:1px solid #ffffff29; background:#141414fa;
  }
  .mobile-tabbar button {
    display:grid; justify-items:center; align-content:center; gap:0;
    border:0; border-radius:6px; background:transparent;
    color:#b1b1b1; min-height:48px; font-weight:680; font-size:.69rem;
  }
  .mobile-tabbar button span { display:block; font-size:23px; font-weight:700; line-height:1.2; }
  .mobile-tabbar button.active { color:#fff; }
  .mobile-tabbar button.active span { color:#78ead4; }
  .detail-view,.player-view { z-index:90; }
  .detail-view { overflow:auto; }
  .detail-panel { padding:56px 14px 30px; }
  .season-picker { border-color:#2b4253; }
  .season-tabs { grid-auto-columns:minmax(218px,75vw); }
  .episode-pages { background:#1c3040; border-color:#2b4253; }
  .episode-button { background:#1c3040; }
  .player-page {
    display:block; padding:0 0 32px; width:100%; min-height:100%;
    background:#08121d;
  }
  .clean-player-frame {
    position:sticky; top:0; z-index:5;
    width:100%; aspect-ratio:16/9; border-radius:0;
    background:#000; box-shadow:0 3px 12px #0007;
  }
  .player-controls { top:7px; right:7px; gap:5px; }
  .player-control-button { min-height:33px; padding:4px 8px; font-size:.7rem; }
  .watch-info { padding:15px 14px 10px; margin:0; }
  .watch-info h2 { font-size:clamp(20px,5.1vw,25px); }
  .watch-meta { margin-bottom:11px; font-size:.78rem; }
  .watch-channel { display:grid; grid-template-columns:41px minmax(0,1fr); gap:8px 10px; padding:11px 0; }
  .watch-channel-avatar { width:40px; height:40px; flex-basis:40px; }
  .watch-channel-copy { min-width:0; }
  .watch-channel-copy strong { font-size:.88rem; }
  .watch-channel-copy span { font-size:.7rem; }
  .watch-channel-actions { display:flex; grid-column:1/-1; gap:7px; }
  .watch-pill { flex:1; min-height:40px; font-size:.78rem; }
  .watch-actions { display:grid; grid-template-columns:repeat(2,minmax(0,1fr)); gap:8px; margin-top:12px; }
  .watch-actions button { min-height:43px; width:100%; padding:8px 9px; font-size:.78rem; }
  .episode-toggle { display:inline-flex!important; }
  .watch-sidebar {
    display:none; position:static; margin:12px 11px 20px; max-height:none;
    padding:14px 10px; border-color:#314859; background:#171717; border-radius:11px;
  }
  .watch-sidebar.open-mobile { display:block; }
  .watch-episode-list { grid-template-columns:1fr; gap:4px; }
  .watch-episode-button { grid-template-columns:62px minmax(0,1fr); }
  .watch-episode-thumb { width:62px; height:44px; }
  .player-episode-pages { padding:6px; }
  body.player-open .mobile-tabbar,
  body.modal-open .mobile-tabbar { display:none; }
}
@media (max-width: 390px) {
  .brand-symbol { width:32px; height:32px; }
  .brand strong { font-size:.93rem; }
  .nav-button { padding:6px 9px; font-size:.69rem; }
  .rail-button { font-size:.68rem; }
  .main-stage { padding-inline:10px; }
  .hero-copy { padding:18px 15px 22px; }
  .hero-copy h2 { font-size:30px; }
  .hero-actions .primary-button,.hero-actions .secondary-button { font-size:.8rem; }
  .player-control-button { padding:4px 6px; font-size:.65rem; }
  .watch-info { padding-inline:11px; }
}
@media (hover:none),(prefers-reduced-motion:reduce) {
  .movie-card { transition:none; }
  .movie-card:hover { transform:none; }
  .hero-art img { filter:none; }
}

/* The compact utilities menu preserves History, Import, Theme and Random on small screens. */
.header-menu { position:relative; flex:0 0 auto; }
.header-menu-button {
  display:inline-flex; align-items:center; justify-content:center; gap:8px;
  min-height:39px; padding:7px 11px;
  background:#203245; color:#efefef; border:1px solid #484848;
  border-radius:7px; font-weight:720; font-size:.78rem; cursor:pointer;
  list-style:none; user-select:none;
}
.header-menu-button::-webkit-details-marker { display:none; }
.header-menu-button::marker { content:""; }
.header-menu[open] .header-menu-button,.header-menu-button:hover { background:#3c3c3c; }
.header-menu-panel {
  position:absolute; top:calc(100% + 12px); right:0; z-index:55;
  display:grid; gap:4px; width:260px; max-width:calc(100vw - 30px);
  padding:10px; border:1px solid #474747; border-radius:10px;
  background:#1b2f41; box-shadow:0 16px 36px #000b;
}
.header-menu-panel .rail-button {
  display:flex;
  width:100%; min-height:45px; padding:9px 12px;
  color:#efefef; font-size:.85rem; text-align:left; justify-content:flex-start;
}
.header-menu-panel .rail-button:hover { background:#2b4253; }
@media (max-width: 767px) {
  .header-menu-button { min-height:35px; padding:5px 9px; font-size:.72rem; }
  .header-menu-button span { display:none; }
  .header-menu-panel { top:calc(100% + 9px); right:-2px; }
}

.watch-episode-thumb {
  position:relative; overflow:hidden; isolation:isolate; flex:0 0 auto;
}
.watch-episode-thumb img {
  position:absolute; inset:0; width:100%; height:100%; object-fit:cover;
  opacity:.77; filter:brightness(.77); z-index:-1;
}
.watch-episode-number {
  display:grid; place-items:center; width:100%; height:100%;
  font-size:1.01rem; font-weight:850; color:#fff;
  text-shadow:0 2px 7px #000;
}
@media (max-width:767px) {
  /* iOS Safari will not zoom the page when an input receives focus. */
  input,select,textarea { font-size:16px!important; }
  .search-console input { font-size:16px!important; }
  .header-menu-panel { max-height:min(60vh,380px); overflow:auto; }
}

.header-menu:not([open]) > .header-menu-panel { display:none!important; }


/* v6: blue-teal visual system + responsive UX on phones/tablets/desktops. */
:root {
  --bg: #091522; --bg-2: #06101b; --panel: #132334;
  --panel-solid: #122131; --panel-2: #1b3041;
  --line: #30485c; --accent: #65dec9; --accent-2: #f4c887;
  --focus: #dffaf5;
}
:root[data-theme="amoled"] {
  --accent:#7cead7; --accent-2:#f4c887;
}
.primary-button,.hero-actions .primary-button {
  background:var(--accent);color:#09252c;
}
.primary-button:hover,.hero-actions .primary-button:hover {
  background:#94f3e1;color:#09252c;
}
.nav-button.active,.nav-button.active:hover {
  color:var(--text);box-shadow:inset 0 -3px 0 var(--accent);
}
.movie-kicker,.detail-info .eyebrow,.hover-cta,.hero-copy .eyebrow { color:#80ebd8; }
.episode-progress[hidden],.auto-next-banner[hidden],.playback-progress-track[hidden] {
  display:none!important;
}
.episode-progress {
  display:block; height:4px; border-radius:4px; overflow:hidden;
  background:#42586a; margin-top:5px; width:100%;
}
.episode-progress i {
  display:block; width:0; height:100%;
  border-radius:4px; background:var(--accent);
  transition:width .1s linear;
}
.continue-progress { background:var(--accent)!important; }
.playback-progress {
  display:grid; gap:8px; margin:12px 0 15px;
  padding:12px 14px; border:1px solid #345066;
  border-radius:10px; background:#132535;
}
.playback-progress-top {
  display:flex; justify-content:space-between; align-items:center;
  gap:12px; flex-wrap:wrap;
}
.playback-progress-top strong { font-size:.88rem; color:#dbf7f2; }
.playback-progress-top span {
  font-size:.84rem; font-weight:720; color:#b6cddd;
  font-variant-numeric:tabular-nums;
}
.playback-progress-track {
  width:100%; height:7px; overflow:hidden;
  background:#364a5e; border-radius:10px;
}
.playback-progress-track > span {
  display:block; height:100%; width:0%; border-radius:10px;
  background:var(--accent); transition:width .14s linear;
}
.playback-progress small {
  font-size:.74rem; color:#b5cad8; line-height:1.45;
}
#playerMarkDoneButton { color:#d9fcf4; border:1px solid #3b6f72; }
#playerMarkDoneButton:hover { background:#21424a;color:#fff; }
.auto-next-banner {
  position:fixed; z-index:110;
  left:50%; bottom:calc(20px + env(safe-area-inset-bottom));
  transform:translateX(-50%);
  width:min(660px,calc(100vw - 24px));
  display:flex; align-items:center; flex-wrap:wrap;
  gap:10px 12px; padding:13px 15px;
  border:1px solid #468578; border-radius:12px;
  background:#132f3b; box-shadow:0 12px 42px #000c;
}
.auto-next-copy {
  flex:1 1 190px; min-width:0; display:grid; gap:3px;
}
.auto-next-copy strong {
  color:#f3fffc; font-size:.97rem;
  overflow-wrap:anywhere;
}
.auto-next-copy span { color:#bbe4db; font-size:.79rem; font-variant-numeric:tabular-nums; }
.auto-next-banner button { min-height:43px; padding:8px 14px; white-space:nowrap; }
.auto-next-banner .ghost-button { background:#1d3949;color:#fff; }
.auto-next-banner .primary-button { background:var(--accent);color:#08232a; }
.hero { isolation:isolate; }
.hero-art { display:none!important; }
/* Make the hero image a SINGLE image only; no second translucent poster overlay. */
.hero-copy { z-index:1; }
.hero-copy h2 { text-shadow:0 2px 16px #000b; }
.hero-hint { color:#b8cbd8; }
.brand small { color:#9bdfd3; }
.header-menu-button { background:#192e40;border-color:#41596b; }
.header-menu-panel { background:#142638;border-color:#426073; }
.header-menu-panel .rail-button { color:#e4f2f7; }
.rail-button:hover,.header-menu-panel .rail-button:hover { background:#284357; }
.watch-pill[aria-pressed="true"] { background:#214d4b;color:#d9fff6; }
.watch-episode-button.current { background:#193a46;box-shadow:inset 3px 0 0 var(--accent); }
.movie-card:hover,.movie-card:focus { box-shadow:0 8px 21px #0009,0 0 0 2px var(--focus); }
:where(a,button,summary,select,input,textarea):focus-visible {
  outline:3px solid var(--focus)!important;outline-offset:3px;
}
/* Scroll to sections without letting a sticky TV header hide the titles. */
html { scroll-padding-top:95px; }
:where(.main-stage,.shelf,.episode-section,.detail-info) { scroll-margin-top:110px; }
.movie-row,.nav-list,.season-tabs { -webkit-overflow-scrolling:touch; }
.movie-row { touch-action:pan-x pan-y; }
@media (max-width:1020px) {
  html {scroll-padding-top:120px;}
}
@media (max-width:767px) {
  /* Non-sticky header fixes headings clipped under it while swiping down. */
  .side-rail { position:relative; top:auto; background:#0d1b2a; }
  .main-stage { padding-top:20px; }
  .topbar { margin-top:0; }
  .topbar h1 { min-height:28px; line-height:1.22; }
  .hero {
    background:
      linear-gradient(0deg,#091522 0%,#091522dd 28%,#09152250 69%,#09152220 100%),
      var(--hero-image) center 25%/cover no-repeat;
  }
  .nav-button { background:#1d3143;color:#e1edf3; }
  .nav-button.active,.nav-button.active:hover {
    color:#08272b; background:var(--accent); box-shadow:none;
  }
  .mobile-tabbar {
    background:#0b1b2afc; border-color:#294557;
  }
  .mobile-tabbar button.active span { color:var(--accent); }
  .movie-card { background:#142437; }
  .movie-card .movie-body { background:#122334; }
  .player-page,.player-view { background:#091623; }
  .watch-info { padding:16px 14px 13px; }
  .playback-progress { padding:10px 12px; margin:12px 0; }
  .playback-progress-top strong { font-size:.8rem; }
  .auto-next-banner { padding:12px 11px; gap:8px; }
  .auto-next-copy { flex-basis:100%; }
  .auto-next-banner button { flex:1; }
  input,select,textarea { font-size:16px!important; }
  body.player-open { overscroll-behavior-y:contain; }
}
@media (min-width:768px) and (max-width:1180px) {
  .player-page {grid-template-columns:minmax(0,1fr) minmax(240px,30%);}
  .watch-sidebar {position:sticky;top:16px;}
}
@media (hover:none),(prefers-reduced-motion:reduce) {
  .playback-progress-track > span,.episode-progress i { transition:none; }
}

/* Explicit hidden state wins over author button/grid layout rules. */
[hidden]:not([hidden="until-found"]) { display:none!important; }

.shelf-arrows {
  display:flex; gap:7px; align-items:center;
  margin-left:auto; padding-left:9px;
}
.shelf-arrows button {
  display:grid; place-items:center;
  width:39px; height:39px; border-radius:50%;
  border:1px solid #416279; background:#1b3344;
  color:#ddf4ef; font-size:1.6rem; cursor:pointer;
}
.shelf-arrows button:hover,.shelf-arrows button:focus-visible {
  border-color:var(--accent);background:#244c56;
}
@media (max-width:767px) {
  /* Touch and trackpad use native horizontal swiping; arrows remain for larger layouts. */
  .shelf-arrows { display:none; }
}
"####;
