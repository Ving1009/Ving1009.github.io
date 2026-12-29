// V Hub Cinema — UI/UX Pro Max Design System (Dark Cinema OLED + Play Crimson).
// Single unified, token-driven stylesheet compiled directly into Rust WebAssembly.
pub const APP_STYLES: &str = r####"
:root {
  color-scheme: dark;
  --bg: #07080d;
  --bg-elevated: #0c0e17;
  --surface-1: #111420;
  --surface-2: #181c2c;
  --surface-3: #23283e;
  --border: rgba(255, 255, 255, 0.1);
  --border-strong: rgba(255, 255, 255, 0.22);
  --text: #f8fafc;
  --text-secondary: #cbd5e1;
  --text-muted: #94a3b8;
  --accent: #e11d48;
  --accent-hover: #f43f5e;
  --accent-soft: rgba(225, 29, 72, 0.16);
  --on-accent: #ffffff;
  --gold: #f59e0b;
  --gold-text: #fcd34d;
  --good: #22c55e;
  --good-soft: rgba(34, 197, 94, 0.16);
  --focus: #ffffff;
  --header-h: 68px;
  --radius-sm: 8px;
  --radius-md: 12px;
  --radius-lg: 16px;
  --radius-xl: 20px;
  --space-1: 4px;
  --space-2: 8px;
  --space-3: 12px;
  --space-4: 16px;
  --space-5: 24px;
  --space-6: 32px;
  --space-7: 48px;
  --shadow-sm: 0 4px 14px rgba(0, 0, 0, 0.35);
  --shadow-md: 0 12px 32px rgba(0, 0, 0, 0.5);
  --shadow-lg: 0 24px 64px rgba(0, 0, 0, 0.68);
  --ease: cubic-bezier(0.22, 1, 0.36, 1);
}

:root[data-theme="amoled"] {
  --bg: #000000;
  --bg-elevated: #050507;
  --surface-1: #0b0c10;
  --surface-2: #14151c;
  --surface-3: #1f212b;
  --border: rgba(255, 255, 255, 0.12);
  --border-strong: rgba(255, 255, 255, 0.26);
}

*,
*::before,
*::after {
  box-sizing: border-box;
}

[hidden]:not([hidden="until-found"]) {
  display: none !important;
}

html {
  min-height: 100%;
  background: var(--bg);
  scroll-padding-top: calc(var(--header-h) + 20px);
  -webkit-text-size-adjust: 100%;
}

body {
  min-height: 100vh;
  margin: 0;
  overflow-x: hidden;
  background: var(--bg);
  color: var(--text);
  font-family: "Inter", system-ui, -apple-system, "Segoe UI", Roboto, Arial, sans-serif;
  font-size: 16px;
  line-height: 1.5;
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
  color: inherit;
  -webkit-tap-highlight-color: transparent;
}

button,
select,
summary {
  cursor: pointer;
}

button {
  touch-action: manipulation;
}

button:disabled {
  opacity: 0.45;
  cursor: not-allowed;
}

img {
  display: block;
  max-width: 100%;
  color: var(--text-muted);
}

h1,
h2,
h3,
p {
  margin: 0;
  overflow-wrap: anywhere;
}

h1,
h2,
h3 {
  text-wrap: balance;
  letter-spacing: -0.025em;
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

/* Vector SVG Icon Tokens */
.icon {
  width: 18px;
  height: 18px;
  flex: 0 0 auto;
  display: block;
}

.icon-star {
  width: 14px;
  height: 14px;
  color: var(--gold);
}

/* Focus Accessibility (WCAG 2.2 AA/AAA) */
:where(button, a, input, select, textarea, summary, [data-focusable]):focus-visible {
  outline: 2.5px solid var(--focus);
  outline-offset: 2px;
}

body.tv-remote-mode :where(button, a, input, select, textarea, summary, [data-focusable]):focus {
  outline: 3.5px solid var(--focus);
  outline-offset: 3px;
}

/* Shared Buttons */
.primary-button,
.secondary-button,
.ghost-button,
.icon-button {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  gap: var(--space-2);
  min-height: 44px;
  padding: 0 18px;
  border-radius: var(--radius-md);
  font-size: 0.92rem;
  font-weight: 600;
  line-height: 1;
  white-space: nowrap;
  transition: background-color 160ms var(--ease), border-color 160ms var(--ease), color 160ms var(--ease), opacity 160ms var(--ease);
}

.primary-button {
  border: 1px solid transparent;
  background: var(--accent);
  color: var(--on-accent);
  box-shadow: 0 6px 20px rgba(225, 29, 72, 0.32);
}

.primary-button:hover:not(:disabled) {
  background: var(--accent-hover);
}

.primary-button:active:not(:disabled) {
  opacity: 0.9;
}

.secondary-button {
  border: 1px solid var(--border-strong);
  background: rgba(255, 255, 255, 0.1);
  color: var(--text);
}

.secondary-button:hover:not(:disabled) {
  background: rgba(255, 255, 255, 0.17);
  border-color: rgba(255, 255, 255, 0.34);
}

.ghost-button {
  border: 1px solid var(--border);
  background: var(--surface-1);
  color: var(--text-secondary);
}

.ghost-button:hover:not(:disabled) {
  background: var(--surface-2);
  border-color: var(--border-strong);
  color: var(--text);
}

.compact {
  min-height: 40px;
  padding: 0 14px;
  font-size: 0.85rem;
}

.icon-button {
  width: 44px;
  height: 44px;
  min-width: 44px;
  min-height: 44px;
  padding: 0;
  border: 1px solid var(--border-strong);
  border-radius: 999px;
  background: var(--surface-2);
  color: var(--text);
}

.icon-button:hover:not(:disabled) {
  background: var(--surface-3);
  border-color: rgba(255, 255, 255, 0.38);
}

.compact-icon {
  width: 40px;
  height: 40px;
  min-width: 40px;
  min-height: 40px;
  border-radius: var(--radius-sm);
}

/* Inputs & Selects */
input,
select,
textarea {
  width: 100%;
  border: 1px solid var(--border);
  border-radius: var(--radius-md);
  background: var(--surface-2);
  color: var(--text);
  transition: border-color 150ms var(--ease), background-color 150ms var(--ease);
}

input,
select {
  min-height: 44px;
  padding: 0 14px;
}

textarea {
  padding: 12px 14px;
  resize: vertical;
  line-height: 1.5;
}

input::placeholder,
textarea::placeholder {
  color: var(--text-muted);
}

input:focus,
select:focus,
textarea:focus {
  border-color: var(--border-strong);
  background: var(--surface-3);
}

select {
  color-scheme: dark;
}

select option {
  background: #111420;
  color: #f8fafc;
}

select option:checked {
  background: var(--accent);
  color: var(--on-accent);
}

/* App Shell & Sticky Glassmorphic Header */
.app-shell {
  min-height: 100vh;
  display: flex;
  flex-direction: column;
}

.site-header {
  position: sticky;
  top: 0;
  z-index: 40;
  min-height: var(--header-h);
  padding-top: env(safe-area-inset-top);
  background: rgba(7, 8, 13, 0.84);
  backdrop-filter: blur(18px);
  -webkit-backdrop-filter: blur(18px);
  border-bottom: 1px solid var(--border);
}

.header-inner {
  max-width: 1640px;
  margin: 0 auto;
  min-height: var(--header-h);
  padding: 10px clamp(14px, 2.2vw, 40px);
  display: flex;
  align-items: center;
  gap: clamp(10px, 1.4vw, 20px);
}

.brand {
  display: inline-flex;
  align-items: center;
  gap: 10px;
  min-height: 44px;
  padding: 2px 6px 2px 2px;
  border: 0;
  border-radius: var(--radius-md);
  background: transparent;
  color: var(--text);
  flex: 0 0 auto;
  text-align: left;
}

.brand-symbol {
  width: 40px;
  height: 40px;
  border-radius: 11px;
  flex: 0 0 auto;
  object-fit: cover;
  border: 1px solid rgba(255, 255, 255, 0.14);
  box-shadow: 0 4px 16px rgba(225, 29, 72, 0.24);
  transition: border-color 180ms var(--ease), box-shadow 180ms var(--ease);
}

.brand:hover .brand-symbol {
  border-color: rgba(244, 63, 94, 0.55);
  box-shadow: 0 6px 20px rgba(225, 29, 72, 0.4);
}

.brand-text {
  display: grid;
  line-height: 1.05;
}

.brand-text strong {
  font-size: 1.08rem;
  font-weight: 900;
  letter-spacing: 0.02em;
}

.brand-text small {
  font-size: 0.62rem;
  font-weight: 700;
  letter-spacing: 0.16em;
  color: var(--accent-hover);
}

.nav-list {
  flex: 1 1 auto;
  min-width: 0;
  overflow-x: auto;
  scrollbar-width: none;
  overscroll-behavior-inline: contain;
}

.nav-list::-webkit-scrollbar {
  display: none;
}

.nav-button-list {
  display: flex;
  align-items: center;
  gap: 3px;
  width: max-content;
}

.nav-button {
  display: inline-flex;
  align-items: center;
  gap: 5px;
  min-height: 40px;
  padding: 0 10px;
  border: 1px solid transparent;
  border-radius: 999px;
  background: transparent;
  color: var(--text-secondary);
  font-size: 0.84rem;
  font-weight: 600;
  white-space: nowrap;
  transition: background-color 150ms var(--ease), color 150ms var(--ease), border-color 150ms var(--ease);
}

.nav-button:hover:not(.active) {
  background: rgba(255, 255, 255, 0.08);
  color: var(--text);
}

.nav-button.active {
  background: var(--accent-soft);
  border-color: rgba(225, 29, 72, 0.45);
  color: var(--text);
}

.nav-count {
  font-size: 0.72rem;
  font-weight: 700;
  font-variant-numeric: tabular-nums;
  padding: 2px 6px;
  border-radius: 999px;
  background: rgba(255, 255, 255, 0.08);
  color: var(--text-muted);
}

.nav-button.active .nav-count {
  background: var(--accent);
  color: var(--on-accent);
}

.header-tools {
  display: flex;
  align-items: center;
  gap: var(--space-2);
  flex: 0 0 auto;
}

.search-bar {
  position: relative;
  display: flex;
  align-items: center;
  width: clamp(165px, 15vw, 250px);
}

.search-icon {
  position: absolute;
  left: 13px;
  pointer-events: none;
  color: var(--text-muted);
  display: flex;
}

.search-bar input {
  min-height: 42px;
  padding: 0 38px 0 38px;
  border-radius: 999px;
  background: var(--surface-1);
  border: 1px solid var(--border);
  font-size: 0.88rem;
}

.search-bar input:focus {
  border-color: rgba(225, 29, 72, 0.65);
  background: var(--surface-2);
}

.search-bar input::-webkit-search-cancel-button {
  display: none;
}

.search-clear {
  position: absolute;
  right: 4px;
  width: 34px;
  height: 34px;
  display: inline-flex;
  align-items: center;
  justify-content: center;
  border: 0;
  border-radius: 999px;
  background: transparent;
  color: var(--text-muted);
}

.search-clear:hover {
  background: rgba(255, 255, 255, 0.1);
  color: var(--text);
}

.header-menu {
  position: relative;
  flex: 0 0 auto;
}

.header-menu-button {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  gap: 8px;
  min-height: 42px;
  padding: 0 14px;
  border: 1px solid var(--border);
  border-radius: 999px;
  background: var(--surface-1);
  color: var(--text);
  font-size: 0.86rem;
  font-weight: 600;
  list-style: none;
  user-select: none;
  transition: background-color 150ms var(--ease), border-color 150ms var(--ease);
}

.header-menu-button::-webkit-details-marker,
.header-menu-button::marker {
  display: none;
  content: "";
}

.header-menu[open] .header-menu-button,
.header-menu-button:hover {
  background: var(--surface-2);
  border-color: var(--border-strong);
}

.header-menu:not([open]) > .header-menu-panel {
  display: none !important;
}

.header-menu-panel {
  position: absolute;
  top: calc(100% + 10px);
  right: 0;
  z-index: 60;
  width: 260px;
  max-width: calc(100vw - 24px);
  padding: 8px;
  display: grid;
  gap: 4px;
  border: 1px solid var(--border-strong);
  border-radius: var(--radius-lg);
  background: var(--surface-1);
  box-shadow: var(--shadow-lg);
}

.menu-item {
  display: flex;
  align-items: center;
  gap: 10px;
  width: 100%;
  min-height: 44px;
  padding: 0 12px;
  border: 0;
  border-radius: var(--radius-sm);
  background: transparent;
  color: var(--text-secondary);
  font-size: 0.88rem;
  font-weight: 500;
  text-align: left;
  transition: background-color 140ms var(--ease), color 140ms var(--ease);
}

.menu-item:hover,
.menu-item.active {
  background: var(--surface-2);
  color: var(--text);
}

.menu-divider {
  height: 1px;
  margin: 4px 6px;
  background: var(--border);
}

/* Main Stage & Cinematic Full-Bleed Hero */
.main-stage {
  flex: 1 1 auto;
  min-width: 0;
}

.hero {
  position: relative;
  isolation: isolate;
  width: 100%;
  min-height: clamp(420px, 56vh, 620px);
  display: flex;
  align-items: flex-end;
  overflow: hidden;
  background:
    linear-gradient(90deg, rgba(7, 8, 13, 0.96) 0%, rgba(7, 8, 13, 0.84) 40%, rgba(7, 8, 13, 0.36) 76%, rgba(7, 8, 13, 0.22) 100%),
    linear-gradient(0deg, var(--bg) 0%, rgba(7, 8, 13, 0.78) 24%, transparent 62%),
    var(--hero-image) 72% 24% / cover no-repeat;
}

:root[data-theme="amoled"] .hero {
  background:
    linear-gradient(90deg, rgba(0, 0, 0, 0.96) 0%, rgba(0, 0, 0, 0.84) 40%, rgba(0, 0, 0, 0.36) 76%, rgba(0, 0, 0, 0.22) 100%),
    linear-gradient(0deg, #000000 0%, rgba(0, 0, 0, 0.8) 24%, transparent 62%),
    var(--hero-image) 72% 24% / cover no-repeat;
}

.hero-inner {
  width: 100%;
  max-width: 1640px;
  margin: 0 auto;
  padding: clamp(32px, 5vw, 64px) clamp(16px, 3vw, 48px) clamp(28px, 4vw, 48px);
  display: flex;
  align-items: flex-end;
  justify-content: space-between;
  gap: var(--space-5);
  flex-wrap: wrap;
}

.hero-copy {
  max-width: 680px;
  display: grid;
  gap: 14px;
}

.hero-eyebrow {
  display: inline-flex;
  align-items: center;
  width: fit-content;
  padding: 5px 12px;
  border-radius: 999px;
  background: rgba(12, 14, 23, 0.78);
  backdrop-filter: blur(8px);
  -webkit-backdrop-filter: blur(8px);
  border: 1px solid rgba(244, 63, 94, 0.55);
  color: #fecdd3;
  font-size: 0.72rem;
  font-weight: 700;
  letter-spacing: 0.1em;
}

.hero-copy h2 {
  font-size: clamp(2rem, 4.4vw, 3.6rem);
  font-weight: 900;
  line-height: 1.04;
  letter-spacing: -0.035em;
  color: var(--text);
  text-shadow: 0 4px 28px rgba(0, 0, 0, 0.65);
}

.hero-meta {
  display: flex;
  flex-wrap: wrap;
  gap: 8px;
}

.hero-pill {
  display: inline-flex;
  align-items: center;
  gap: 5px;
  padding: 4px 10px;
  border-radius: 999px;
  background: rgba(16, 18, 28, 0.78);
  border: 1px solid rgba(255, 255, 255, 0.16);
  color: var(--text-secondary);
  font-size: 0.78rem;
  font-weight: 600;
  font-variant-numeric: tabular-nums;
}

.hero-pill-rating {
  color: var(--gold-text);
  border-color: rgba(245, 158, 11, 0.35);
}

.hero-synopsis {
  max-width: 60ch;
  color: var(--text-secondary);
  font-size: clamp(0.92rem, 1.05vw, 1.04rem);
  line-height: 1.58;
  display: -webkit-box;
  -webkit-line-clamp: 3;
  -webkit-box-orient: vertical;
  overflow: hidden;
  text-shadow: 0 1px 10px rgba(0, 0, 0, 0.7);
}

.hero-actions {
  display: flex;
  flex-wrap: wrap;
  gap: 12px;
  margin-top: 6px;
}

.hero-cta,
.hero-cta-secondary {
  min-height: 48px;
  padding: 0 24px;
  font-size: 0.96rem;
}

.hero-switcher {
  display: inline-flex;
  align-items: center;
  gap: 10px;
  padding: 6px 10px;
  border-radius: 999px;
  background: rgba(16, 18, 28, 0.75);
  border: 1px solid var(--border);
  backdrop-filter: blur(10px);
}

.hero-arrow {
  width: 36px;
  height: 36px;
  display: inline-flex;
  align-items: center;
  justify-content: center;
  border: 0;
  border-radius: 999px;
  background: transparent;
  color: var(--text-secondary);
}

.hero-arrow:hover {
  background: rgba(255, 255, 255, 0.12);
  color: var(--text);
}

.hero-dots {
  display: inline-flex;
  align-items: center;
  gap: 6px;
}

.hero-dot {
  width: 8px;
  height: 8px;
  padding: 0;
  border: 0;
  border-radius: 999px;
  background: rgba(255, 255, 255, 0.28);
  transition: width 180ms var(--ease), background-color 180ms var(--ease);
}

.hero-dot.active {
  width: 24px;
  background: var(--accent);
}

/* Stage Content & Shelves */
.stage-content {
  max-width: 1640px;
  margin: 0 auto;
  padding: clamp(24px, 3vw, 40px) clamp(16px, 3vw, 48px) 96px;
  display: grid;
  gap: clamp(28px, 3.5vw, 44px);
}

.eyebrow {
  margin: 0 0 4px;
  color: var(--accent-hover);
  font-size: 0.72rem;
  font-weight: 700;
  letter-spacing: 0.12em;
  text-transform: uppercase;
}

.shelf {
  min-width: 0;
}

.section-heading {
  display: flex;
  align-items: flex-end;
  justify-content: space-between;
  gap: var(--space-3);
  margin-bottom: var(--space-4);
}

.section-heading h2 {
  font-size: clamp(1.25rem, 1.8vw, 1.65rem);
  font-weight: 800;
  line-height: 1.2;
}

.compact-heading {
  align-items: center;
  margin-bottom: var(--space-3);
}

.compact-heading h3 {
  font-size: 1.1rem;
  font-weight: 700;
}

.section-note {
  color: var(--text-muted);
  font-size: 0.82rem;
}

.section-actions {
  display: inline-flex;
  align-items: center;
  gap: 8px;
}

.shelf-more {
  display: inline-flex;
  align-items: center;
  gap: 4px;
  min-height: 38px;
  padding: 0 10px;
  border: 0;
  border-radius: var(--radius-sm);
  background: transparent;
  color: var(--text-secondary);
  font-size: 0.86rem;
  font-weight: 600;
}

.shelf-more:hover {
  background: var(--surface-2);
  color: var(--text);
}

.shelf-arrows {
  display: inline-flex;
  align-items: center;
  gap: 6px;
}

.shelf-arrows button {
  width: 36px;
  height: 36px;
  display: inline-flex;
  align-items: center;
  justify-content: center;
  border: 1px solid var(--border);
  border-radius: 999px;
  background: var(--surface-1);
  color: var(--text-secondary);
  transition: background-color 150ms var(--ease), border-color 150ms var(--ease), color 150ms var(--ease);
}

.shelf-arrows button:hover {
  background: var(--surface-2);
  border-color: var(--border-strong);
  color: var(--text);
}

/* Carousels & Grid */
.movie-row {
  display: grid;
  grid-auto-flow: column;
  grid-auto-columns: clamp(160px, 14.5vw, 218px);
  gap: clamp(12px, 1.2vw, 18px);
  overflow-x: auto;
  overscroll-behavior-inline: contain;
  scroll-snap-type: x proximity;
  padding: 4px 2px 14px;
  scrollbar-width: thin;
  scrollbar-color: var(--surface-3) transparent;
}

.continue-row {
  grid-auto-columns: clamp(240px, 22vw, 310px);
}

.mini-row {
  grid-auto-columns: clamp(148px, 14vw, 188px);
}

.movie-row > * {
  scroll-snap-align: start;
}

.movie-grid {
  display: grid;
  grid-template-columns: repeat(auto-fill, minmax(175px, 1fr));
  gap: clamp(14px, 1.4vw, 20px);
}

/* Editorial Streaming Poster Card */
.movie-card {
  display: flex;
  flex-direction: column;
  min-width: 0;
  padding: 0;
  border: 1px solid var(--border);
  border-radius: var(--radius-md);
  background: var(--surface-1);
  color: var(--text);
  text-align: left;
  overflow: hidden;
  content-visibility: auto;
  contain-intrinsic-size: auto 310px;
  transition: border-color 180ms var(--ease), box-shadow 180ms var(--ease), background-color 180ms var(--ease);
}

.movie-card:hover,
.movie-card:focus-visible {
  border-color: rgba(255, 255, 255, 0.34);
  background: var(--surface-2);
  box-shadow: var(--shadow-md);
}

.poster-wrap {
  position: relative;
  display: block;
  width: 100%;
  aspect-ratio: 2 / 3;
  overflow: hidden;
  background: var(--surface-2);
}

.poster {
  width: 100%;
  height: 100%;
  object-fit: cover;
  transition: transform 260ms var(--ease);
}

.movie-card:hover .poster,
.movie-card:focus-visible .poster {
  transform: scale(1.045);
}

.poster-scrim {
  position: absolute;
  inset: 0;
  background: linear-gradient(
    180deg,
    rgba(7, 8, 13, 0.55) 0%,
    transparent 30%,
    transparent 62%,
    rgba(7, 8, 13, 0.86) 100%
  );
  pointer-events: none;
}

.card-top-badges {
  position: absolute;
  top: 8px;
  left: 8px;
  right: 8px;
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 6px;
  pointer-events: none;
}

.card-rating {
  display: inline-flex;
  align-items: center;
  gap: 4px;
  padding: 3px 7px;
  border-radius: 6px;
  background: rgba(7, 8, 13, 0.8);
  backdrop-filter: blur(6px);
  color: var(--gold-text);
  font-size: 0.74rem;
  font-weight: 700;
  font-variant-numeric: tabular-nums;
}

.card-fav-indicator {
  width: 26px;
  height: 26px;
  display: inline-flex;
  align-items: center;
  justify-content: center;
  border-radius: 999px;
  background: rgba(225, 29, 72, 0.9);
  color: #ffffff;
}

.card-fav-indicator .icon {
  width: 13px;
  height: 13px;
}

.card-ep-badge {
  position: absolute;
  left: 8px;
  bottom: 10px;
  max-width: calc(100% - 16px);
  padding: 3px 8px;
  border-radius: 6px;
  background: rgba(7, 8, 13, 0.82);
  border: 1px solid rgba(255, 255, 255, 0.14);
  color: var(--text);
  font-size: 0.72rem;
  font-weight: 600;
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
}

.card-play-overlay {
  position: absolute;
  inset: 0;
  display: flex;
  align-items: center;
  justify-content: center;
  opacity: 0;
  background: rgba(7, 8, 13, 0.34);
  transition: opacity 180ms var(--ease);
  pointer-events: none;
}

.card-play-overlay .icon {
  width: 44px;
  height: 44px;
  padding: 12px;
  border-radius: 999px;
  background: var(--accent);
  color: var(--on-accent);
  box-shadow: 0 8px 24px rgba(225, 29, 72, 0.5);
}

.movie-card:hover .card-play-overlay,
.movie-card:focus-visible .card-play-overlay {
  opacity: 1;
}

.card-progress {
  position: absolute;
  left: 0;
  right: 0;
  bottom: 0;
  height: 3px;
  background: rgba(255, 255, 255, 0.22);
}

.card-progress i {
  display: block;
  height: 100%;
  background: var(--accent);
}

.movie-body {
  display: grid;
  gap: 3px;
  padding: 11px 12px 13px;
}

.movie-title {
  font-size: 0.92rem;
  font-weight: 700;
  line-height: 1.32;
  color: var(--text);
  display: -webkit-box;
  -webkit-line-clamp: 2;
  -webkit-box-orient: vertical;
  overflow: hidden;
}

.movie-sub {
  font-size: 0.76rem;
  color: var(--text-muted);
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
}

/* Continue Watching Cards */
.continue-card {
  display: grid;
  padding: 0;
  border: 1px solid var(--border);
  border-radius: var(--radius-md);
  background: var(--surface-1);
  color: var(--text);
  text-align: left;
  overflow: hidden;
  transition: border-color 160ms var(--ease), background-color 160ms var(--ease);
}

.continue-card:hover,
.continue-card:focus-visible {
  border-color: var(--border-strong);
  background: var(--surface-2);
}

.continue-thumb-wrap {
  position: relative;
  display: block;
  aspect-ratio: 16 / 9;
  overflow: hidden;
  background: var(--surface-2);
}

.continue-thumb {
  width: 100%;
  height: 100%;
  object-fit: cover;
}

.continue-scrim {
  position: absolute;
  inset: 0;
  background: linear-gradient(180deg, transparent 35%, rgba(7, 8, 13, 0.8) 100%);
}

.continue-play-badge {
  position: absolute;
  right: 10px;
  bottom: 12px;
  width: 34px;
  height: 34px;
  display: inline-flex;
  align-items: center;
  justify-content: center;
  border-radius: 999px;
  background: var(--accent);
  color: var(--on-accent);
  box-shadow: var(--shadow-sm);
}

.continue-play-badge .icon {
  width: 15px;
  height: 15px;
}

.continue-progress-track {
  position: absolute;
  left: 0;
  right: 0;
  bottom: 0;
  height: 4px;
  background: rgba(255, 255, 255, 0.22);
}

.continue-progress-track i {
  display: block;
  height: 100%;
  background: var(--accent);
}

.continue-info {
  display: grid;
  gap: 3px;
  padding: 11px 12px 13px;
}

.continue-info strong,
.continue-info span {
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.continue-info strong {
  font-size: 0.92rem;
  font-weight: 700;
}

.continue-info span {
  font-size: 0.78rem;
  color: var(--text-muted);
}

/* Library Header & Filter Bar */
.library-header {
  display: flex;
  align-items: flex-end;
  justify-content: space-between;
  gap: var(--space-3);
  flex-wrap: wrap;
  margin-bottom: var(--space-4);
}

.library-title-row {
  display: flex;
  align-items: center;
  gap: 12px;
  flex-wrap: wrap;
}

.library-title-row h1 {
  font-size: clamp(1.45rem, 2.2vw, 2rem);
  font-weight: 800;
  line-height: 1.15;
}

.result-pill {
  padding: 4px 10px;
  border-radius: 999px;
  background: var(--surface-2);
  border: 1px solid var(--border);
  color: var(--text-secondary);
  font-size: 0.8rem;
  font-weight: 600;
  font-variant-numeric: tabular-nums;
}

.filters-shell {
  margin-bottom: var(--space-5);
}

.filters-toggle {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 12px;
  width: 100%;
  min-height: 46px;
  padding: 0 16px;
  border: 1px solid var(--border);
  border-radius: var(--radius-md);
  background: var(--surface-1);
  color: var(--text);
  font-size: 0.88rem;
  font-weight: 600;
  list-style: none;
  transition: border-color 150ms var(--ease), background-color 150ms var(--ease);
}

.filters-toggle::-webkit-details-marker,
.filters-toggle::marker {
  display: none;
  content: "";
}

.filters-toggle:hover {
  background: var(--surface-2);
  border-color: var(--border-strong);
}

.filters-shell[open] .filters-toggle {
  border-color: rgba(225, 29, 72, 0.5);
  border-radius: var(--radius-md) var(--radius-md) 0 0;
}

.filters-toggle-main {
  display: inline-flex;
  align-items: center;
  gap: 8px;
}

.filter-active-badge {
  min-width: 20px;
  height: 20px;
  padding: 0 6px;
  display: inline-flex;
  align-items: center;
  justify-content: center;
  border-radius: 999px;
  background: var(--accent);
  color: var(--on-accent);
  font-size: 0.72rem;
  font-weight: 700;
}

.filters-toggle-hint {
  color: var(--text-muted);
  font-size: 0.8rem;
  font-weight: 500;
}

.filter-bar {
  display: grid;
  grid-template-columns: repeat(6, minmax(0, 1fr));
  gap: 12px;
  padding: 16px;
  border: 1px solid var(--border);
  border-top: 0;
  border-radius: 0 0 var(--radius-md) var(--radius-md);
  background: var(--surface-1);
}

.filter-field,
.field {
  display: grid;
  gap: 6px;
  min-width: 0;
}

.filter-field span,
.field span {
  color: var(--text-secondary);
  font-size: 0.78rem;
  font-weight: 600;
}

.empty-state,
.empty-note {
  grid-column: 1 / -1;
  padding: 28px 20px;
  border: 1px dashed var(--border-strong);
  border-radius: var(--radius-md);
  background: var(--surface-1);
  color: var(--text-secondary);
  text-align: center;
  font-size: 0.94rem;
}

/* Detail Modal */
.detail-view {
  position: fixed;
  inset: 0;
  z-index: 80;
  overflow-y: auto;
  overscroll-behavior: contain;
  background: rgba(7, 8, 13, 0.94);
}

.detail-backdrop {
  position: fixed;
  inset: 0;
  background-size: cover;
  background-position: center;
  opacity: 0.16;
  filter: blur(22px) saturate(1.2);
  transform: scale(1.06);
  pointer-events: auto;
}

.detail-panel {
  position: relative;
  z-index: 1;
  max-width: 1380px;
  margin: 0 auto;
  min-height: 100vh;
  padding: clamp(28px, 4vw, 56px) clamp(16px, 3vw, 44px) 72px;
  display: grid;
  grid-template-columns: minmax(210px, 290px) minmax(0, 1fr);
  gap: clamp(24px, 3.5vw, 52px);
  align-items: start;
}

.detail-view .close-button {
  position: fixed;
  top: max(16px, calc(env(safe-area-inset-top) + 12px));
  right: max(18px, calc(env(safe-area-inset-right) + 18px));
  z-index: 10;
  background: rgba(16, 18, 28, 0.9);
  backdrop-filter: blur(10px);
}

.detail-poster-wrap {
  position: sticky;
  top: 28px;
}

.detail-poster {
  width: 100%;
  aspect-ratio: 2 / 3;
  object-fit: cover;
  border-radius: var(--radius-lg);
  border: 1px solid var(--border-strong);
  background: var(--surface-2);
  box-shadow: var(--shadow-lg);
}

.detail-info {
  min-width: 0;
  display: grid;
  gap: var(--space-4);
}

.detail-info h2 {
  font-size: clamp(1.8rem, 3.2vw, 3rem);
  font-weight: 900;
  line-height: 1.08;
}

.original-title {
  margin-top: -8px;
  color: var(--text-muted);
  font-size: 0.95rem;
  font-weight: 600;
}

.detail-desc {
  max-width: 65ch;
  color: var(--text-secondary);
  font-size: 0.98rem;
  line-height: 1.65;
}

.detail-meta {
  display: flex;
  flex-wrap: wrap;
  gap: 8px;
}

.badge {
  display: inline-flex;
  align-items: center;
  gap: 5px;
  min-height: 28px;
  padding: 4px 10px;
  border-radius: 999px;
  background: var(--surface-2);
  border: 1px solid var(--border);
  color: var(--text-secondary);
  font-size: 0.78rem;
  font-weight: 600;
}

.badge-rating {
  color: var(--gold-text);
  border-color: rgba(245, 158, 11, 0.35);
  background: rgba(245, 158, 11, 0.12);
}

.badge-genre {
  color: var(--text);
}

.detail-actions {
  display: flex;
  flex-wrap: wrap;
  gap: 10px;
}

.detail-actions .secondary-button[aria-pressed="true"] {
  background: var(--accent-soft);
  border-color: rgba(225, 29, 72, 0.55);
  color: #fda4af;
}

/* Rating Bar */
.rating-box {
  display: grid;
  gap: 10px;
  padding: 14px 16px;
  border: 1px solid var(--border);
  border-radius: var(--radius-md);
  background: var(--surface-1);
}

.rating-label {
  font-size: 0.82rem;
  font-weight: 600;
  color: var(--text-secondary);
}

.rating-buttons {
  display: flex;
  flex-wrap: wrap;
  gap: 6px;
}

.rating-button {
  width: 38px;
  height: 38px;
  display: inline-flex;
  align-items: center;
  justify-content: center;
  border: 1px solid var(--border);
  border-radius: var(--radius-sm);
  background: var(--surface-2);
  color: var(--text-secondary);
  font-size: 0.84rem;
  font-weight: 700;
  font-variant-numeric: tabular-nums;
  transition: background-color 140ms var(--ease), border-color 140ms var(--ease), color 140ms var(--ease);
}

.rating-button:hover {
  border-color: var(--border-strong);
  color: var(--text);
}

.rating-button.active {
  background: var(--gold);
  border-color: var(--gold);
  color: #09090b;
}

/* Season Picker */
.season-picker {
  padding: 18px;
  border: 1px solid var(--border);
  border-radius: var(--radius-lg);
  background: var(--surface-1);
  display: grid;
  gap: 14px;
}

.season-picker-header {
  display: flex;
  align-items: flex-end;
  justify-content: space-between;
  gap: 12px;
  flex-wrap: wrap;
}

.season-picker-header h3 {
  font-size: 1.2rem;
  font-weight: 800;
}

.season-count {
  padding: 4px 10px;
  border-radius: 999px;
  background: var(--surface-2);
  border: 1px solid var(--border);
  color: var(--text-secondary);
  font-size: 0.78rem;
  font-weight: 600;
}

.season-quick {
  display: grid;
  gap: 6px;
  max-width: 560px;
  font-size: 0.8rem;
  font-weight: 600;
  color: var(--text-secondary);
}

.season-tabs {
  display: grid;
  grid-template-columns: repeat(auto-fill, minmax(220px, 1fr));
  gap: 10px;
}

.season-card {
  display: flex;
  flex-direction: column;
  gap: 8px;
  min-height: 112px;
  padding: 13px 14px;
  border: 1px solid var(--border);
  border-radius: var(--radius-md);
  background: var(--surface-2);
  color: var(--text);
  text-align: left;
  transition: border-color 150ms var(--ease), background-color 150ms var(--ease);
}

.season-card:hover {
  border-color: var(--border-strong);
  background: var(--surface-3);
}

.season-card.active {
  border-color: var(--accent);
  background: rgba(225, 29, 72, 0.14);
  box-shadow: inset 0 0 0 1px var(--accent);
}

.season-card-top,
.season-card-bottom {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 8px;
  width: 100%;
}

.season-index {
  color: var(--text-muted);
  font-size: 0.72rem;
  font-weight: 700;
  letter-spacing: 0.08em;
  text-transform: uppercase;
}

.season-kind {
  padding: 2px 7px;
  border-radius: 6px;
  background: rgba(255, 255, 255, 0.08);
  color: var(--text-secondary);
  font-size: 0.7rem;
  font-weight: 700;
}

.season-card.active .season-kind {
  background: var(--accent);
  color: var(--on-accent);
}

.season-card-title {
  font-size: 0.94rem;
  font-weight: 700;
  line-height: 1.32;
}

.season-card-bottom {
  margin-top: auto;
  color: var(--text-secondary);
  font-size: 0.78rem;
}

.season-card-bottom strong {
  color: var(--text);
  font-variant-numeric: tabular-nums;
}

.season-selected-info {
  padding: 10px 12px;
  border-radius: var(--radius-sm);
  background: var(--surface-2);
  color: var(--text-secondary);
  font-size: 0.84rem;
}

/* Episode Section */
.episode-section {
  display: grid;
  gap: 14px;
}

.episode-section-header {
  display: flex;
  align-items: flex-end;
  justify-content: space-between;
  gap: 12px;
  flex-wrap: wrap;
}

.episode-section-header h3 {
  font-size: 1.2rem;
  font-weight: 800;
}

.episode-jump {
  display: flex;
  align-items: center;
  gap: 8px;
}

.episode-jump label {
  font-size: 0.82rem;
  font-weight: 600;
  color: var(--text-secondary);
  white-space: nowrap;
}

.episode-jump input {
  width: 96px;
  min-height: 40px;
  padding: 0 10px;
  font-variant-numeric: tabular-nums;
}

.episode-pages {
  display: flex;
  align-items: center;
  justify-content: space-between;
  flex-wrap: wrap;
  gap: 10px;
  padding: 10px 12px;
  border: 1px solid var(--border);
  border-radius: var(--radius-md);
  background: var(--surface-1);
}

.episode-page-label {
  display: inline-flex;
  align-items: center;
  gap: 8px;
  color: var(--text-secondary);
  font-size: 0.82rem;
  font-weight: 600;
}

.episode-page-label select {
  width: auto;
  min-width: 128px;
  min-height: 40px;
  padding: 0 10px;
}

.episode-range {
  color: var(--text-muted);
  font-size: 0.82rem;
  font-variant-numeric: tabular-nums;
}

.episode-grid {
  display: grid;
  grid-template-columns: repeat(auto-fill, minmax(136px, 1fr));
  gap: 8px;
}

.episode-button {
  display: grid;
  align-content: center;
  gap: 4px;
  min-height: 68px;
  padding: 10px 12px;
  border: 1px solid var(--border);
  border-radius: var(--radius-sm);
  background: var(--surface-1);
  color: var(--text);
  text-align: left;
  transition: border-color 140ms var(--ease), background-color 140ms var(--ease);
}

.episode-button:hover {
  border-color: var(--border-strong);
  background: var(--surface-2);
}

.episode-button.current {
  border-color: var(--accent);
  background: var(--accent-soft);
  box-shadow: inset 0 0 0 1px var(--accent);
}

.episode-button.watched {
  border-color: rgba(34, 197, 94, 0.45);
}

.episode-button strong {
  font-size: 0.88rem;
  font-weight: 700;
  line-height: 1.25;
}

.episode-button small {
  font-size: 0.74rem;
  color: var(--text-muted);
}

.episode-progress {
  display: block;
  width: 100%;
  height: 3px;
  margin-top: 4px;
  border-radius: 999px;
  overflow: hidden;
  background: rgba(255, 255, 255, 0.14);
}

.episode-progress i {
  display: block;
  height: 100%;
  background: var(--accent);
}

.episode-button.watched .episode-progress i {
  background: var(--good);
}

/* Comments & Related */
.comments-panel,
.related-panel,
.import-box {
  padding: 18px;
  border: 1px solid var(--border);
  border-radius: var(--radius-lg);
  background: var(--surface-1);
  display: grid;
  gap: 14px;
}

.comment-form {
  display: grid;
  grid-template-columns: minmax(0, 1fr) auto;
  gap: 10px;
}

.comment-list {
  display: grid;
  gap: 10px;
}

.comment-item {
  display: grid;
  gap: 4px;
  padding: 12px 14px;
  border-radius: var(--radius-md);
  background: var(--surface-2);
  border: 1px solid var(--border);
}

.comment-meta {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 10px;
}

.comment-meta strong {
  font-size: 0.86rem;
}

.comment-meta time {
  color: var(--text-muted);
  font-size: 0.76rem;
}

.comment-item p {
  color: var(--text-secondary);
  font-size: 0.9rem;
}

/* Theater Watch Page */
.player-view {
  position: fixed;
  inset: 0;
  z-index: 100;
  overflow-y: auto;
  overscroll-behavior: contain;
  background: #05060a;
  color: var(--text);
}

.player-page {
  display: grid;
  grid-template-columns: minmax(0, 1fr) minmax(300px, 370px);
  gap: clamp(16px, 2vw, 28px);
  max-width: 1760px;
  margin: 0 auto;
  padding: max(16px, env(safe-area-inset-top)) clamp(16px, 2.2vw, 36px) 48px;
}

.watch-column {
  min-width: 0;
}

.clean-player-frame {
  position: relative;
  width: 100%;
  aspect-ratio: 16 / 9;
  overflow: hidden;
  border-radius: var(--radius-lg);
  background: #000000;
  border: 1px solid var(--border);
  box-shadow: var(--shadow-lg);
}

.clean-player-frame video,
.clean-player-frame iframe {
  position: absolute;
  inset: 0;
  width: 100%;
  height: 100%;
  border: 0;
  background: #000000;
  object-fit: contain;
}

.player-controls {
  position: absolute;
  top: 12px;
  right: 12px;
  z-index: 4;
  display: flex;
  flex-wrap: wrap;
  gap: 8px;
  transition: opacity 180ms var(--ease), transform 180ms var(--ease);
}

.player-view.controls-hidden .player-controls {
  opacity: 0;
  pointer-events: none;
  transform: translateY(-6px);
}

.player-view.controls-hidden .player-controls:focus-within {
  opacity: 1;
  pointer-events: auto;
  transform: none;
}

.player-control-button {
  display: inline-flex;
  align-items: center;
  gap: 6px;
  min-height: 40px;
  padding: 0 14px;
  border: 1px solid rgba(255, 255, 255, 0.25);
  border-radius: 999px;
  background: rgba(7, 8, 13, 0.82);
  backdrop-filter: blur(10px);
  color: #ffffff;
  font-size: 0.82rem;
  font-weight: 600;
}

.player-control-button:hover {
  background: rgba(24, 28, 44, 0.96);
  border-color: rgba(255, 255, 255, 0.45);
}

.watch-info {
  display: grid;
  gap: 14px;
  padding: 20px 2px 12px;
}

.watch-info h2 {
  font-size: clamp(1.3rem, 2vw, 1.85rem);
  font-weight: 800;
  line-height: 1.2;
}

.watch-meta {
  color: var(--text-muted);
  font-size: 0.9rem;
}

.playback-progress {
  display: grid;
  gap: 8px;
  padding: 12px 14px;
  border: 1px solid var(--border);
  border-radius: var(--radius-md);
  background: var(--surface-1);
}

.playback-progress-top {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 10px;
  flex-wrap: wrap;
}

.playback-progress-top strong {
  font-size: 0.88rem;
  color: var(--text);
}

.playback-progress-top span {
  font-size: 0.82rem;
  font-weight: 600;
  color: var(--text-secondary);
  font-variant-numeric: tabular-nums;
}

.playback-progress-track {
  width: 100%;
  height: 6px;
  border-radius: 999px;
  overflow: hidden;
  background: var(--surface-3);
}

.playback-progress-track > span {
  display: block;
  height: 100%;
  width: 0;
  background: var(--accent);
  transition: width 150ms linear;
}

.playback-progress small {
  color: var(--text-muted);
  font-size: 0.78rem;
}

.watch-channel {
  display: flex;
  align-items: center;
  gap: 12px;
  flex-wrap: wrap;
  padding: 14px 0;
  border-top: 1px solid var(--border);
  border-bottom: 1px solid var(--border);
}

.watch-channel-avatar {
  width: 46px;
  height: 46px;
  border-radius: 999px;
  object-fit: cover;
  border: 1px solid var(--border);
  background: var(--surface-2);
  flex: 0 0 46px;
}

.watch-channel-copy {
  flex: 1 1 180px;
  min-width: 0;
  display: grid;
  gap: 2px;
}

.watch-channel-copy strong {
  font-size: 0.94rem;
}

.watch-channel-copy span {
  color: var(--text-muted);
  font-size: 0.8rem;
}

.watch-channel-actions {
  display: flex;
  flex-wrap: wrap;
  gap: 8px;
}

.watch-pill {
  display: inline-flex;
  align-items: center;
  gap: 6px;
  min-height: 40px;
  padding: 0 14px;
  border: 1px solid var(--border);
  border-radius: 999px;
  background: var(--surface-1);
  color: var(--text);
  font-size: 0.84rem;
  font-weight: 600;
}

.watch-pill:hover {
  background: var(--surface-2);
  border-color: var(--border-strong);
}

.watch-pill[aria-pressed="true"] {
  background: var(--accent-soft);
  border-color: rgba(225, 29, 72, 0.55);
  color: #fda4af;
}

.watch-actions {
  display: flex;
  flex-wrap: wrap;
  gap: 8px;
}

.episode-toggle {
  display: none;
}

.mark-done-btn {
  border-color: rgba(34, 197, 94, 0.45);
  color: #86efac;
}

.mark-done-btn:hover {
  background: var(--good-soft);
  color: #dcfce7;
}

.auto-next-banner {
  position: fixed;
  left: 50%;
  bottom: calc(20px + env(safe-area-inset-bottom));
  transform: translateX(-50%);
  z-index: 120;
  width: min(620px, calc(100vw - 24px));
  padding: 14px 16px;
  display: flex;
  align-items: center;
  flex-wrap: wrap;
  gap: 10px 12px;
  border: 1px solid rgba(225, 29, 72, 0.55);
  border-radius: var(--radius-lg);
  background: rgba(16, 18, 28, 0.96);
  backdrop-filter: blur(16px);
  box-shadow: var(--shadow-lg);
}

.auto-next-copy {
  flex: 1 1 200px;
  min-width: 0;
  display: grid;
  gap: 2px;
}

.auto-next-copy strong {
  font-size: 0.95rem;
}

.auto-next-copy span {
  font-size: 0.8rem;
  color: var(--text-secondary);
  font-variant-numeric: tabular-nums;
}

/* Watch Sidebar */
.watch-sidebar {
  position: sticky;
  top: 16px;
  align-self: start;
  max-height: calc(100vh - 32px);
  overflow-y: auto;
  padding: 16px;
  border: 1px solid var(--border);
  border-radius: var(--radius-lg);
  background: var(--surface-1);
  display: grid;
  gap: 12px;
  align-content: start;
}

.player-season-label {
  display: grid;
  gap: 6px;
  font-size: 0.8rem;
  font-weight: 600;
  color: var(--text-secondary);
}

.player-episode-pages {
  padding: 8px;
  gap: 6px;
  background: var(--surface-2);
}

.player-page-label {
  flex: 1 1 auto;
  justify-content: center;
}

.player-page-label select {
  min-width: 84px;
  min-height: 36px;
}

.watch-episode-list {
  display: grid;
  gap: 6px;
}

.watch-episode-button {
  display: grid;
  grid-template-columns: 74px minmax(0, 1fr);
  align-items: center;
  gap: 10px;
  width: 100%;
  min-height: 64px;
  padding: 6px;
  border: 1px solid transparent;
  border-radius: var(--radius-sm);
  background: transparent;
  color: var(--text);
  text-align: left;
  transition: background-color 140ms var(--ease), border-color 140ms var(--ease);
}

.watch-episode-button:hover {
  background: var(--surface-2);
}

.watch-episode-button.current {
  background: var(--accent-soft);
  border-color: rgba(225, 29, 72, 0.45);
}

.watch-episode-thumb {
  position: relative;
  width: 74px;
  height: 48px;
  border-radius: 6px;
  overflow: hidden;
  isolation: isolate;
  background: var(--surface-2);
  display: grid;
  place-items: center;
}

.watch-episode-thumb img {
  position: absolute;
  inset: 0;
  width: 100%;
  height: 100%;
  object-fit: cover;
  opacity: 0.65;
  z-index: -1;
}

.watch-episode-number {
  font-size: 0.92rem;
  font-weight: 800;
  color: #ffffff;
  text-shadow: 0 2px 8px rgba(0, 0, 0, 0.9);
  font-variant-numeric: tabular-nums;
}

.watch-episode-copy {
  display: grid;
  gap: 2px;
  min-width: 0;
}

.watch-episode-copy strong,
.watch-episode-copy span {
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.watch-episode-copy strong {
  font-size: 0.84rem;
  font-weight: 600;
}

.watch-episode-copy span {
  font-size: 0.74rem;
  color: var(--text-muted);
}

.player-view:fullscreen {
  background: #000000;
  overflow: hidden;
}

.player-view:fullscreen .player-page {
  display: block;
  padding: 0;
  max-width: none;
  width: 100vw;
  height: 100vh;
}

.player-view:fullscreen .clean-player-frame {
  position: fixed;
  inset: 0;
  width: 100vw;
  height: 100vh;
  aspect-ratio: auto;
  border-radius: 0;
  border: 0;
}

.player-view:fullscreen .watch-info,
.player-view:fullscreen .watch-sidebar {
  display: none;
}

/* Side Drawers (Admin & History) */
.drawer-panel {
  position: fixed;
  top: 0;
  right: 0;
  bottom: 0;
  z-index: 95;
  width: min(560px, 100vw);
  overflow-y: auto;
  overscroll-behavior: contain;
  padding: max(20px, env(safe-area-inset-top)) 22px max(24px, env(safe-area-inset-bottom));
  border-left: 1px solid var(--border-strong);
  background: var(--bg-elevated);
  box-shadow: var(--shadow-lg);
  display: grid;
  align-content: start;
  gap: 18px;
}

.panel-header {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 12px;
}

.panel-header h2 {
  font-size: 1.45rem;
  font-weight: 800;
}

.movie-form {
  display: grid;
  gap: 14px;
}

.form-grid {
  display: grid;
  grid-template-columns: repeat(2, minmax(0, 1fr));
  gap: 12px;
}

.form-actions {
  display: flex;
  flex-wrap: wrap;
  gap: 10px;
}

.import-box pre {
  margin: 0;
  padding: 12px;
  max-height: 220px;
  overflow: auto;
  border-radius: var(--radius-sm);
  background: var(--surface-2);
  color: var(--text-secondary);
  font-size: 0.82rem;
  white-space: pre-wrap;
}

.history-list {
  display: grid;
  gap: 10px;
}

.history-clear {
  justify-self: start;
}

.history-item {
  display: grid;
  grid-template-columns: 56px minmax(0, 1fr) auto;
  gap: 12px;
  align-items: center;
  padding: 10px;
  border: 1px solid var(--border);
  border-radius: var(--radius-md);
  background: var(--surface-1);
}

.history-item img {
  width: 56px;
  aspect-ratio: 2 / 3;
  object-fit: cover;
  border-radius: 6px;
}

.history-copy {
  display: grid;
  gap: 3px;
  min-width: 0;
}

.history-copy strong,
.history-copy span {
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.history-copy strong {
  font-size: 0.9rem;
}

.history-copy span {
  font-size: 0.78rem;
  color: var(--text-muted);
}

.history-actions {
  display: inline-flex;
  align-items: center;
  gap: 6px;
}

/* Modal & Toast */
.modal {
  position: fixed;
  inset: 0;
  z-index: 130;
  display: grid;
  place-items: center;
  padding: 20px;
  background: rgba(0, 0, 0, 0.8);
  backdrop-filter: blur(8px);
}

.modal-card {
  width: min(480px, 100%);
  padding: 28px;
  border: 1px solid var(--border-strong);
  border-radius: var(--radius-xl);
  background: var(--surface-1);
  box-shadow: var(--shadow-lg);
  display: grid;
  gap: 12px;
}

.modal-card h2 {
  font-size: 1.5rem;
  font-weight: 800;
}

.modal-copy {
  color: var(--text-secondary);
  font-size: 0.92rem;
}

.modal-actions {
  display: flex;
  flex-wrap: wrap;
  gap: 10px;
  margin-top: 8px;
}

.toast {
  position: fixed;
  left: 50%;
  bottom: calc(22px + env(safe-area-inset-bottom));
  z-index: 150;
  transform: translateX(-50%);
  max-width: min(560px, calc(100vw - 32px));
  padding: 12px 18px;
  border: 1px solid var(--border-strong);
  border-radius: 999px;
  background: rgba(16, 18, 28, 0.96);
  backdrop-filter: blur(12px);
  color: var(--text);
  font-size: 0.88rem;
  font-weight: 600;
  box-shadow: var(--shadow-md);
}

/* Mobile Bottom Tabbar */
.mobile-tabbar {
  display: none;
}

/* Responsive Breakpoints */
@media (max-width: 1380px) and (min-width: 1025px) {
  .nav-button:not(.active) .nav-count {
    display: none;
  }
}

@media (max-width: 1180px) {
  .filter-bar {
    grid-template-columns: repeat(3, minmax(0, 1fr));
  }

  .player-page {
    grid-template-columns: minmax(0, 1fr) 310px;
  }
}

@media (max-width: 1024px) {
  .header-inner {
    display: grid;
    grid-template-columns: auto minmax(0, 1fr);
    grid-template-rows: auto auto;
    gap: 10px 14px;
    padding-block: 10px;
  }

  .brand {
    grid-column: 1;
    grid-row: 1;
  }

  .header-tools {
    grid-column: 2;
    grid-row: 1;
    justify-content: flex-end;
  }

  .search-bar {
    width: min(320px, 100%);
    flex: 1 1 auto;
  }

  .nav-list {
    grid-column: 1 / -1;
    grid-row: 2;
    mask-image: linear-gradient(90deg, #000 0%, #000 calc(100% - 28px), transparent 100%);
    -webkit-mask-image: linear-gradient(90deg, #000 0%, #000 calc(100% - 28px), transparent 100%);
  }

  .nav-button-list {
    padding-right: 24px;
  }

  .detail-panel {
    grid-template-columns: 200px minmax(0, 1fr);
    gap: 24px;
  }

  .player-page {
    grid-template-columns: 1fr;
  }

  .watch-sidebar {
    position: static;
    max-height: none;
  }

  .watch-episode-list {
    grid-template-columns: repeat(2, minmax(0, 1fr));
  }
}

@media (max-width: 767px) {
  :root {
    --header-h: 108px;
  }

  .header-inner {
    gap: 8px 10px;
    padding: 8px 14px;
  }

  .brand-symbol {
    width: 34px;
    height: 34px;
  }

  .brand-text strong {
    font-size: 0.98rem;
  }

  .header-menu-button span {
    display: none;
  }

  .header-menu-button {
    width: 42px;
    padding: 0;
  }

  .search-bar input {
    font-size: 16px;
  }

  input,
  select,
  textarea {
    font-size: 16px;
  }

  .hero {
    min-height: 430px;
    background:
      linear-gradient(0deg, var(--bg) 0%, rgba(7, 8, 13, 0.94) 36%, rgba(7, 8, 13, 0.48) 74%, rgba(7, 8, 13, 0.28) 100%),
      var(--hero-image) center 20% / cover no-repeat;
  }

  :root[data-theme="amoled"] .hero {
    background:
      linear-gradient(0deg, #000000 0%, rgba(0, 0, 0, 0.95) 36%, rgba(0, 0, 0, 0.48) 74%, rgba(0, 0, 0, 0.28) 100%),
      var(--hero-image) center 20% / cover no-repeat;
  }

  .hero-inner {
    padding: 24px 14px 22px;
    gap: 14px;
  }

  .hero-copy h2 {
    font-size: clamp(1.75rem, 7.5vw, 2.4rem);
  }

  .hero-synopsis {
    -webkit-line-clamp: 2;
  }

  .hero-actions {
    width: 100%;
  }

  .hero-cta,
  .hero-cta-secondary {
    flex: 1 1 44%;
    padding: 0 14px;
    font-size: 0.9rem;
  }

  .hero-switcher {
    width: 100%;
    justify-content: space-between;
  }

  .stage-content {
    padding: 20px 14px calc(88px + env(safe-area-inset-bottom));
    gap: 24px;
  }

  .shelf-arrows {
    display: none;
  }

  .filter-bar {
    grid-template-columns: repeat(2, minmax(0, 1fr));
    gap: 10px;
    padding: 12px;
  }

  .filters-toggle-hint {
    display: none;
  }

  .movie-grid {
    grid-template-columns: repeat(2, minmax(0, 1fr));
    gap: 10px;
  }

  .movie-row {
    grid-auto-columns: clamp(138px, 40vw, 180px);
    gap: 10px;
  }

  .continue-row {
    grid-auto-columns: clamp(220px, 74vw, 280px);
  }

  .detail-panel {
    grid-template-columns: 1fr;
    padding: 60px 14px 40px;
    gap: 16px;
  }

  .detail-poster-wrap {
    position: static;
  }

  .detail-poster {
    width: min(40vw, 156px);
  }

  .detail-actions button {
    flex: 1 1 45%;
  }

  .season-tabs {
    display: grid;
    grid-template-columns: none;
    grid-auto-flow: column;
    grid-auto-columns: minmax(220px, 78vw);
    overflow-x: auto;
    padding-bottom: 8px;
  }

  .episode-jump {
    width: 100%;
  }

  .episode-jump input {
    flex: 1 1 auto;
  }

  .episode-grid {
    grid-template-columns: repeat(2, minmax(0, 1fr));
  }

  .player-page {
    padding: 0 0 36px;
    gap: 0;
  }

  .clean-player-frame {
    position: sticky;
    top: 0;
    z-index: 6;
    border-radius: 0;
    border-inline: 0;
  }

  .player-controls {
    top: 8px;
    right: 8px;
    gap: 6px;
  }

  .player-control-button {
    min-height: 36px;
    padding: 0 10px;
    font-size: 0.76rem;
  }

  .watch-info {
    padding: 16px 14px 12px;
  }

  .watch-actions {
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 1fr));
  }

  .episode-toggle {
    display: inline-flex;
  }

  .watch-sidebar {
    display: none;
    margin: 12px 14px 0;
  }

  .watch-sidebar.open-mobile {
    display: grid;
  }

  .watch-episode-list {
    grid-template-columns: 1fr;
  }

  .form-grid {
    grid-template-columns: 1fr;
  }

  .history-item {
    grid-template-columns: 48px minmax(0, 1fr);
  }

  .history-actions {
    grid-column: 1 / -1;
    justify-content: flex-end;
  }

  .mobile-tabbar {
    position: fixed;
    left: 0;
    right: 0;
    bottom: 0;
    z-index: 45;
    display: grid;
    grid-template-columns: repeat(4, minmax(0, 1fr));
    padding: 6px 8px calc(8px + env(safe-area-inset-bottom));
    background: rgba(11, 13, 21, 0.94);
    backdrop-filter: blur(18px);
    -webkit-backdrop-filter: blur(18px);
    border-top: 1px solid var(--border);
  }

  .mobile-tabbar button {
    display: grid;
    justify-items: center;
    align-content: center;
    gap: 4px;
    min-height: 48px;
    border: 0;
    border-radius: var(--radius-sm);
    background: transparent;
    color: var(--text-muted);
    font-size: 0.7rem;
    font-weight: 600;
  }

  .mobile-tabbar button .icon {
    width: 20px;
    height: 20px;
  }

  .mobile-tabbar button.active {
    color: var(--text);
  }

  .mobile-tabbar button.active .icon {
    color: var(--accent-hover);
  }

  body.modal-open .mobile-tabbar,
  body.player-open .mobile-tabbar {
    display: none;
  }

  .toast {
    bottom: calc(74px + env(safe-area-inset-bottom));
  }
}

@media (max-width: 390px) {
  .header-inner {
    padding-inline: 10px;
  }

  .stage-content {
    padding-inline: 10px;
  }

  .hero-inner {
    padding-inline: 12px;
  }

  .movie-grid {
    gap: 8px;
  }

  .movie-body {
    padding: 9px 10px 11px;
  }
}

@media (prefers-reduced-motion: reduce) {
  *,
  *::before,
  *::after {
    animation-duration: 0.01ms !important;
    transition-duration: 0.01ms !important;
    scroll-behavior: auto !important;
  }

  .movie-card:hover .poster,
  .movie-card:focus-visible .poster {
    transform: none;
  }
}
"####;
