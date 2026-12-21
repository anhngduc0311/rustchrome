pub const CHROME_BAR_HEIGHT: u32 = 122;

pub fn chrome_ui_html() -> &'static str {
    r##"<!DOCTYPE html>
<html lang="vi">
<head>
<meta charset="UTF-8" />
<style>
  :root {
    /* Default: Frost Dark Glass (matches icy snow-wave aesthetic) */
    --shell-bg: #0e1015;
    --shell-bg-2: #151821;
    --tab-active-bg: rgba(255, 255, 255, 0.11);
    --tab-active-border: rgba(196, 224, 255, 0.24);
    --tab-hover-bg: rgba(255, 255, 255, 0.06);
    --tab-divider: rgba(196, 224, 255, 0.14);
    --text-primary: #eef4ff;
    --text-secondary: #9aa7bd;
    --omnibox-bg: rgba(10, 12, 17, 0.78);
    --omnibox-hover-bg: rgba(22, 27, 38, 0.9);
    --omnibox-focus-bg: #0b0d12;
    --omnibox-border: rgba(190, 220, 255, 0.18);
    --site-chip-bg: rgba(255, 255, 255, 0.08);
    --border-color: rgba(190, 220, 255, 0.14);
    --btn-hover: rgba(200, 225, 255, 0.12);
    --btn-active: rgba(200, 225, 255, 0.2);
    --accent: #8ab4f8;
    --secure: #81c995;
    --star-active: #8ab4f8;
    --frost-opacity: 1;
    --snow-fill: #dcecff;
    --snow-glow: rgba(185, 222, 255, 0.55);
  }
  body.light {
    --shell-bg: #eef4fc;
    --shell-bg-2: #ffffff;
    --tab-active-bg: #ffffff;
    --tab-active-border: rgba(11, 87, 208, 0.18);
    --tab-hover-bg: rgba(11, 87, 208, 0.06);
    --tab-divider: rgba(31, 31, 31, 0.14);
    --text-primary: #1f1f1f;
    --text-secondary: #4c5564;
    --omnibox-bg: #e7eef9;
    --omnibox-hover-bg: #dce6f6;
    --omnibox-focus-bg: #ffffff;
    --omnibox-border: rgba(11, 87, 208, 0.18);
    --site-chip-bg: #ffffff;
    --border-color: #d7e2f2;
    --btn-hover: rgba(11, 87, 208, 0.09);
    --btn-active: rgba(11, 87, 208, 0.16);
    --accent: #0b57d0;
    --secure: #146c2e;
    --star-active: #0b57d0;
    --frost-opacity: 0.45;
    --snow-fill: #b9d7fb;
    --snow-glow: rgba(66, 133, 244, 0.3);
  }
  * { box-sizing: border-box; margin: 0; padding: 0; user-select: none; }
  html, body {
    width: 100%;
    height: 122px;
    overflow: hidden;
    font-family: 'Segoe UI Variable Text', 'Segoe UI', system-ui, -apple-system, sans-serif;
    background: var(--shell-bg);
    color: var(--text-primary);
    -webkit-font-smoothing: antialiased;
  }

  .chrome-shell {
    position: relative;
    width: 100%;
    height: 122px;
    background: linear-gradient(180deg, var(--shell-bg) 0%, var(--shell-bg-2) 100%);
    border-bottom: 1px solid var(--border-color);
    overflow: hidden;
  }

  /* Snowy icy wave cap along the very top edge */
  .snow-cap {
    position: absolute;
    top: 0;
    left: 0;
    width: 100%;
    height: 10px;
    pointer-events: none;
    z-index: 10;
    filter: drop-shadow(0 1px 6px var(--snow-glow));
  }

  /* Frosted ice-crystal & snow-speckle corner overlays */
  .frost-corner {
    position: absolute;
    top: 0;
    bottom: 0;
    width: 240px;
    pointer-events: none;
    z-index: 1;
    opacity: var(--frost-opacity);
  }
  .frost-left { left: 0; }
  .frost-right { right: 0; transform: scaleX(-1); }

  /* Subtle top inner glass rim */
  .glass-rim {
    position: absolute;
    inset: 4px 0 0 0;
    border-top: 1px solid rgba(210, 232, 255, 0.22);
    pointer-events: none;
    z-index: 2;
  }

  .layer {
    position: relative;
    z-index: 5;
  }

  /* Tab strip + Window controls: 44px */
  .tab-strip-row {
    height: 44px;
    padding-top: 8px;
    display: flex;
    align-items: flex-end;
  }

  .brand-logo {
    width: 34px;
    height: 34px;
    margin-left: 8px;
    margin-bottom: 1px;
    display: flex;
    align-items: center;
    justify-content: center;
    flex-shrink: 0;
    cursor: grab;
  }

  .tab-strip {
    flex: 1;
    min-width: 0;
    height: 36px;
    display: flex;
    align-items: flex-end;
    padding: 0 4px;
    gap: 4px;
    overflow-x: auto;
    scrollbar-width: none;
  }
  .tab-strip::-webkit-scrollbar { display: none; }

  .tab {
    height: 32px;
    min-width: 112px;
    max-width: 230px;
    flex: 0 1 200px;
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 0 8px 0 11px;
    margin-bottom: 2px;
    border-radius: 10px;
    border: 1px solid transparent;
    background: transparent;
    color: var(--text-secondary);
    font-size: 12.5px;
    cursor: pointer;
    position: relative;
    transition: background 0.14s ease, color 0.14s ease, border-color 0.14s ease;
  }
  .tab:hover:not(.active) {
    background: var(--tab-hover-bg);
    color: var(--text-primary);
  }
  .tab.active {
    background: var(--tab-active-bg);
    border-color: var(--tab-active-border);
    color: var(--text-primary);
    font-weight: 500;
    box-shadow: 0 2px 10px rgba(0, 0, 0, 0.22), inset 0 1px 0 rgba(220, 238, 255, 0.22);
  }

  .tab-icon {
    width: 15px;
    height: 15px;
    flex-shrink: 0;
    display: flex;
    align-items: center;
    justify-content: center;
  }
  .tab-icon img {
    width: 15px;
    height: 15px;
    border-radius: 3px;
    object-fit: contain;
  }
  .spinner {
    width: 13px;
    height: 13px;
    border: 2px solid var(--border-color);
    border-top-color: var(--accent);
    border-radius: 50%;
    animation: spin 0.7s linear infinite;
  }
  @keyframes spin { to { transform: rotate(360deg); } }

  .tab-title {
    flex: 1;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .tab-close {
    width: 19px;
    height: 19px;
    border-radius: 50%;
    border: none;
    background: transparent;
    color: var(--text-secondary);
    display: flex;
    align-items: center;
    justify-content: center;
    cursor: pointer;
    flex-shrink: 0;
    opacity: 0.65;
    transition: background 0.12s, opacity 0.12s, color 0.12s;
  }
  .tab:hover .tab-close,
  .tab.active .tab-close { opacity: 1; }
  .tab-close:hover {
    background: var(--btn-hover);
    color: var(--text-primary);
  }

  .new-tab-btn {
    width: 28px;
    height: 28px;
    margin-bottom: 4px;
    margin-left: 2px;
    border-radius: 50%;
    border: none;
    background: transparent;
    color: var(--text-secondary);
    cursor: pointer;
    display: flex;
    align-items: center;
    justify-content: center;
    flex-shrink: 0;
    transition: background 0.14s, color 0.14s;
  }
  .new-tab-btn:hover { background: var(--btn-hover); color: var(--text-primary); }

  /* Draggable spacer fills empty tab bar space */
  .drag-spacer {
    flex: 1;
    min-width: 36px;
    height: 36px;
    cursor: default;
  }

  /* Custom Windows 11 frameless window controls */
  .win-controls {
    display: flex;
    align-items: center;
    height: 36px;
    padding-right: 4px;
    gap: 2px;
    flex-shrink: 0;
  }
  .win-btn {
    width: 38px;
    height: 30px;
    border-radius: 8px;
    border: none;
    background: transparent;
    color: var(--text-secondary);
    cursor: pointer;
    display: flex;
    align-items: center;
    justify-content: center;
    transition: background 0.12s, color 0.12s;
  }
  .win-btn:hover {
    background: var(--btn-hover);
    color: var(--text-primary);
  }
  .win-btn.close:hover {
    background: #e81123;
    color: #ffffff;
  }

  /* Toolbar: 46px */
  .toolbar {
    height: 46px;
    display: flex;
    align-items: center;
    padding: 0 10px;
    gap: 3px;
  }
  .nav-btn {
    width: 32px;
    height: 32px;
    border-radius: 50%;
    border: none;
    background: transparent;
    color: var(--text-secondary);
    cursor: pointer;
    display: flex;
    align-items: center;
    justify-content: center;
    flex-shrink: 0;
    transition: background 0.12s ease, color 0.12s ease;
  }
  .nav-btn:hover {
    background: var(--btn-hover);
    color: var(--text-primary);
  }
  .nav-btn:active { background: var(--btn-active); }

  .toolbar-divider {
    width: 1px;
    height: 18px;
    background: var(--border-color);
    margin: 0 4px;
    flex-shrink: 0;
  }

  .omnibox-wrap {
    flex: 1;
    height: 34px;
    background: var(--omnibox-bg);
    border-radius: 17px;
    border: 1px solid var(--omnibox-border);
    display: flex;
    align-items: center;
    padding: 0 6px 0 5px;
    gap: 8px;
    margin: 0 6px;
    transition: background 0.14s ease, border-color 0.14s ease, box-shadow 0.14s ease;
  }
  .omnibox-wrap:hover {
    background: var(--omnibox-hover-bg);
    border-color: rgba(196, 224, 255, 0.32);
  }
  .omnibox-wrap:focus-within {
    background: var(--omnibox-focus-bg);
    border-color: var(--accent);
    box-shadow: 0 0 0 2px rgba(138, 180, 248, 0.22);
  }
  .site-chip {
    width: 24px;
    height: 24px;
    border-radius: 50%;
    background: var(--site-chip-bg);
    display: flex;
    align-items: center;
    justify-content: center;
    color: var(--text-secondary);
    flex-shrink: 0;
  }
  .site-chip.secure { color: var(--secure); }

  #omnibox {
    flex: 1;
    border: none;
    background: transparent;
    color: var(--text-primary);
    font-size: 13.5px;
    outline: none;
    user-select: text;
    min-width: 80px;
  }
  #omnibox::placeholder { color: var(--text-secondary); opacity: 0.85; }

  .star-btn {
    width: 26px;
    height: 26px;
    border-radius: 50%;
    border: none;
    background: transparent;
    color: var(--text-secondary);
    cursor: pointer;
    display: flex;
    align-items: center;
    justify-content: center;
    flex-shrink: 0;
    transition: background 0.12s, color 0.12s;
  }
  .star-btn:hover { background: var(--btn-hover); color: var(--text-primary); }
  .star-btn.active { color: var(--star-active); }

  .cws-install-btn {
    display: none;
    height: 28px;
    padding: 0 12px;
    border-radius: 14px;
    border: 1px solid rgba(129, 201, 149, 0.4);
    background: #146c2e;
    color: #ffffff;
    font-size: 12px;
    font-weight: 600;
    cursor: pointer;
    align-items: center;
    gap: 6px;
    flex-shrink: 0;
    transition: background 0.14s, transform 0.1s;
  }
  .cws-install-btn.visible { display: flex; }
  .cws-install-btn:hover { background: #188038; }
  .cws-install-btn:disabled { opacity: 0.72; cursor: wait; }

  .zoom-group {
    display: flex;
    align-items: center;
    background: var(--omnibox-bg);
    border: 1px solid var(--border-color);
    border-radius: 14px;
    height: 26px;
    padding: 0 2px;
    margin-right: 2px;
  }
  .zoom-btn {
    width: 22px;
    height: 22px;
    border-radius: 50%;
    border: none;
    background: transparent;
    color: var(--text-secondary);
    font-size: 14px;
    cursor: pointer;
    display: flex;
    align-items: center;
    justify-content: center;
  }
  .zoom-btn:hover { background: var(--btn-hover); color: var(--text-primary); }
  .zoom-pill {
    font-size: 11px;
    font-weight: 500;
    padding: 0 5px;
    height: 22px;
    border-radius: 11px;
    border: none;
    background: transparent;
    color: var(--text-secondary);
    cursor: pointer;
  }
  .zoom-pill:hover { background: var(--btn-hover); color: var(--text-primary); }

  .ext-btn-wrap {
    position: relative;
    display: flex;
    align-items: center;
  }
  .ext-badge {
    position: absolute;
    top: 2px;
    right: 2px;
    min-width: 14px;
    height: 14px;
    padding: 0 3px;
    border-radius: 7px;
    background: var(--accent);
    color: #0e1015;
    font-size: 9.5px;
    font-weight: 700;
    display: none;
    align-items: center;
    justify-content: center;
    pointer-events: none;
  }
  body.light .ext-badge { color: #ffffff; }
  .ext-badge.visible { display: flex; }

  /* Bookmarks bar: 31px */
  .bookmarks-bar {
    height: 31px;
    display: flex;
    align-items: center;
    padding: 0 12px;
    gap: 2px;
    overflow-x: auto;
    scrollbar-width: none;
  }
  .bookmarks-bar::-webkit-scrollbar { display: none; }
  .bm-item {
    height: 24px;
    padding: 0 9px;
    border-radius: 12px;
    border: none;
    background: transparent;
    color: var(--text-secondary);
    font-size: 12px;
    cursor: pointer;
    display: flex;
    align-items: center;
    gap: 6px;
    max-width: 168px;
    flex-shrink: 0;
    transition: background 0.12s, color 0.12s;
  }
  .bm-item:hover {
    background: var(--btn-hover);
    color: var(--text-primary);
  }
  .bm-favicon {
    width: 14px;
    height: 14px;
    border-radius: 2px;
    flex-shrink: 0;
    pointer-events: none;
  }
  .bm-item.dragging { opacity: 0.45; }
  .bm-item.drop-before { box-shadow: inset 2.5px 0 0 var(--accent); }
  .bm-item.drop-after { box-shadow: inset -2.5px 0 0 var(--accent); }
  .bm-item.drop-into-folder {
    background: rgba(138, 180, 248, 0.24);
    box-shadow: 0 0 0 1.5px var(--accent);
  }
  .bm-label {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .bm-folder {
    color: var(--text-primary);
    font-weight: 500;
  }
  .bm-folder svg {
    color: #fbbc05;
    flex-shrink: 0;
  }
  .inline-folder-form {
    display: none;
    align-items: center;
    gap: 4px;
    background: var(--omnibox-bg);
    border: 1px solid var(--accent);
    border-radius: 12px;
    padding: 0 6px;
    height: 24px;
    flex-shrink: 0;
  }
  .inline-folder-form.visible { display: flex; }
  .inline-folder-input {
    width: 140px;
    border: none;
    background: transparent;
    color: var(--text-primary);
    font-size: 12px;
    outline: none;
    user-select: text;
  }
  .inline-folder-ok, .inline-folder-cancel {
    border: none;
    background: transparent;
    color: var(--accent);
    font-size: 11.5px;
    font-weight: 600;
    cursor: pointer;
    padding: 0 4px;
  }
  .inline-folder-cancel { color: var(--text-secondary); }
</style>
</head>
<body>
  <div class="chrome-shell">
    <!-- Icy snow-wave cap along top edge -->
    <svg class="snow-cap" viewBox="0 0 1440 12" preserveAspectRatio="none">
      <defs>
        <linearGradient id="snowGrad" x1="0" y1="0" x2="0" y2="1">
          <stop offset="0%" stop-color="#f2f8ff" stop-opacity="0.98"/>
          <stop offset="55%" stop-color="#cde4ff" stop-opacity="0.92"/>
          <stop offset="100%" stop-color="#9dc6f7" stop-opacity="0.25"/>
        </linearGradient>
      </defs>
      <path fill="url(#snowGrad)" d="M0,0 L1440,0 L1440,5.5 C1390,8.2 1345,3.2 1290,6.2 C1235,9.0 1190,3.8 1130,6.0 C1070,8.4 1020,3.5 960,5.8 C900,8.2 845,3.4 790,6.0 C730,8.6 680,3.6 620,5.8 C560,8.2 505,3.2 450,6.2 C390,8.8 340,3.5 280,5.8 C220,8.2 165,3.4 110,6.0 C55,8.4 25,4.2 0,5.5 Z"/>
    </svg>

    <!-- Frosted ice-crystal corner texture (Left) -->
    <svg class="frost-corner frost-left" viewBox="0 0 240 122" preserveAspectRatio="none">
      <defs>
        <radialGradient id="frostGlow" cx="0%" cy="10%" r="90%">
          <stop offset="0%" stop-color="#d8ecff" stop-opacity="0.22"/>
          <stop offset="45%" stop-color="#b4d6ff" stop-opacity="0.08"/>
          <stop offset="100%" stop-color="#b4d6ff" stop-opacity="0"/>
        </radialGradient>
      </defs>
      <rect width="240" height="122" fill="url(#frostGlow)"/>
      <g stroke="#e6f2ff" stroke-linecap="round" opacity="0.24" fill="none">
        <path d="M-4,14 L46,42 M6,4 L28,58 M18,0 L62,24 M0,48 L36,96 M14,68 L54,116 M32,10 L10,64 M56,2 L32,46" stroke-width="0.9"/>
        <path d="M2,88 L72,118 M24,42 L84,78 M68,6 L112,26 M44,0 L94,16" stroke-width="0.6" opacity="0.7"/>
      </g>
      <g fill="#f0f7ff" opacity="0.48">
        <circle cx="14" cy="22" r="1.1"/><circle cx="28" cy="14" r="0.9"/><circle cx="44" cy="28" r="0.8"/>
        <circle cx="10" cy="54" r="1.2"/><circle cx="22" cy="76" r="0.9"/><circle cx="38" cy="62" r="0.7"/>
        <circle cx="16" cy="98" r="1.1"/><circle cx="52" cy="86" r="0.8"/><circle cx="74" cy="18" r="0.8"/>
        <circle cx="92" cy="12" r="0.7"/><circle cx="64" cy="46" r="0.7"/><circle cx="32" cy="108" r="1.0"/>
        <circle cx="8" cy="36" r="0.8"/><circle cx="48" cy="14" r="1.0"/><circle cx="118" cy="14" r="0.6"/>
      </g>
    </svg>

    <!-- Frosted ice-crystal corner texture (Right, mirrored) -->
    <svg class="frost-corner frost-right" viewBox="0 0 240 122" preserveAspectRatio="none">
      <rect width="240" height="122" fill="url(#frostGlow)"/>
      <g stroke="#e6f2ff" stroke-linecap="round" opacity="0.28" fill="none">
        <path d="M-4,14 L52,46 M6,4 L34,64 M18,0 L70,28 M0,48 L42,102 M14,68 L58,118 M32,10 L10,68 M56,2 L32,52" stroke-width="0.95"/>
        <path d="M2,88 L78,120 M24,42 L88,80 M68,6 L118,28 M44,0 L98,18" stroke-width="0.65" opacity="0.75"/>
      </g>
      <g fill="#f0f7ff" opacity="0.55">
        <circle cx="14" cy="22" r="1.2"/><circle cx="28" cy="14" r="1.0"/><circle cx="44" cy="28" r="0.9"/>
        <circle cx="10" cy="54" r="1.2"/><circle cx="22" cy="76" r="1.0"/><circle cx="38" cy="62" r="0.8"/>
        <circle cx="16" cy="98" r="1.1"/><circle cx="52" cy="86" r="0.9"/><circle cx="74" cy="18" r="0.9"/>
        <circle cx="92" cy="12" r="0.7"/><circle cx="64" cy="46" r="0.8"/><circle cx="32" cy="108" r="1.0"/>
        <circle cx="8" cy="36" r="0.9"/><circle cx="48" cy="14" r="1.1"/><circle cx="118" cy="14" r="0.65"/>
      </g>
    </svg>

    <div class="glass-rim"></div>

    <!-- Top row: Logo + Tabs + Drag region + Window Controls -->
    <div class="tab-strip-row layer">
      <div class="brand-logo" id="brandDrag" title="RustChrome">
        <svg width="18" height="18" viewBox="0 0 24 24">
          <path fill="#EA4335" d="M12 2a10 10 0 0 1 8.66 5H12a5 5 0 0 0-4.33 2.5L3.34 7A10 10 0 0 1 12 2Z"/>
          <path fill="#FBBC05" d="M20.66 7A10 10 0 0 1 12 22l4.33-7.5A5 5 0 0 0 12 7h8.66Z"/>
          <path fill="#34A853" d="M12 22A10 10 0 0 1 3.34 7l4.33 7.5A5 5 0 0 0 12 17v5Z"/>
          <circle cx="12" cy="12" r="4.6" fill="#ffffff"/>
          <circle cx="12" cy="12" r="3.6" fill="#4285F4"/>
        </svg>
      </div>

      <div class="tab-strip" id="tabStrip"></div>

      <div class="win-controls">
        <button class="win-btn" id="btnWinMin" title="Thu nhỏ">
          <svg width="12" height="12" viewBox="0 0 12 12"><line x1="1" y1="6" x2="11" y2="6" stroke="currentColor" stroke-width="1.3"/></svg>
        </button>
        <button class="win-btn" id="btnWinMax" title="Phóng to / Khôi phục">
          <svg width="11" height="11" viewBox="0 0 12 12"><rect x="1.5" y="1.5" width="9" height="9" rx="1.2" fill="none" stroke="currentColor" stroke-width="1.3"/></svg>
        </button>
        <button class="win-btn close" id="btnWinClose" title="Đóng">
          <svg width="12" height="12" viewBox="0 0 12 12"><line x1="2" y1="2" x2="10" y2="10" stroke="currentColor" stroke-width="1.35" stroke-linecap="round"/><line x1="10" y1="2" x2="2" y2="10" stroke="currentColor" stroke-width="1.35" stroke-linecap="round"/></svg>
        </button>
      </div>
    </div>

    <!-- Toolbar -->
    <div class="toolbar layer">
      <button class="nav-btn" id="btnBack" title="Quay lại (Alt+Left)">
        <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M19 12H5"/><path d="m12 19-7-7 7-7"/></svg>
      </button>
      <button class="nav-btn" id="btnForward" title="Tiến tới (Alt+Right)">
        <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M5 12h14"/><path d="m12 5 7 7-7 7"/></svg>
      </button>
      <button class="nav-btn" id="btnReload" title="Tải lại (Ctrl+R)">
        <svg width="15" height="15" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M21 12a9 9 0 1 1-2.64-6.36L21 8"/><path d="M21 3v5h-5"/></svg>
      </button>
      <button class="nav-btn" id="btnHome" title="Tab mới / Trang chủ">
        <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="m3 10 9-7 9 7v10a2 2 0 0 1-2 2h-4v-7h-6v7H5a2 2 0 0 1-2-2z"/></svg>
      </button>

      <div class="omnibox-wrap">
        <div class="site-chip" id="secIcon"></div>
        <input id="omnibox" type="text" placeholder="Tìm kiếm trên Google hoặc nhập địa chỉ web" autocomplete="off" spellcheck="false" />
        <button class="star-btn" id="btnStar" title="Đánh dấu trang này (Ctrl+D)"></button>
      </div>

      <button class="cws-install-btn" id="btnCwsInstall" title="Cài tiện ích này vào RustChrome"></button>

      <div class="zoom-group" title="Thu phóng trang">
        <button class="zoom-btn" id="btnZoomOut" title="Thu nhỏ">&minus;</button>
        <button class="zoom-pill" id="btnZoomReset" title="Đặt lại 100%">100%</button>
        <button class="zoom-btn" id="btnZoomIn" title="Phóng to">+</button>
      </div>

      <div class="toolbar-divider"></div>

      <div class="ext-btn-wrap">
        <button class="nav-btn" id="btnExtensions" title="Tiện ích mở rộng (Extensions)">
          <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round"><path d="M19.439 7.85c-.049.322.059.648.289.878l1.568 1.568c.47.47.706 1.087.706 1.704s-.235 1.233-.706 1.704l-1.611 1.611a.98.98 0 0 1-.837.276c-.47-.07-.802-.48-.968-.925a2.501 2.501 0 1 0-3.214 3.214c.446.166.855.497.925.968a.979.979 0 0 1-.276.837l-1.61 1.61a2.404 2.404 0 0 1-1.705.707 2.402 2.402 0 0 1-1.704-.706l-1.568-1.568a1.026 1.026 0 0 0-.877-.29c-.493.074-.84.504-1.02.968a2.5 2.5 0 1 1-3.237-3.237c.464-.18.894-.527.967-1.02a1.026 1.026 0 0 0-.289-.877l-1.568-1.568A2.402 2.402 0 0 1 1.998 12c0-.617.236-1.234.706-1.704L4.315 8.685a.98.98 0 0 1 .837-.276c.47.07.802.48.968.925a2.501 2.501 0 1 0 3.214-3.214c-.446-.166-.855-.497-.925-.968a.979.979 0 0 1 .276-.837l1.61-1.61a2.404 2.404 0 0 1 1.705-.707 2.402 2.402 0 0 1 1.704.706l1.568 1.568c.23.23.556.338.877.29.493-.074.84-.504 1.02-.968a2.5 2.5 0 1 1 3.237 3.237c-.464.18-.894.527-.967 1.02Z"/></svg>
        </button>
        <span class="ext-badge" id="extBadge">0</span>
      </div>
      <button class="nav-btn" id="btnHistory" title="Lịch sử (Ctrl+H)">
        <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round"><circle cx="12" cy="12" r="9"/><polyline points="12 7 12 12 15.5 14"/></svg>
      </button>
      <button class="nav-btn" id="btnBookmarks" title="Quản lý dấu trang">
        <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round"><path d="m19 21-7-4-7 4V5a2 2 0 0 1 2-2h10a2 2 0 0 1 2 2z"/></svg>
      </button>
      <button class="nav-btn" id="btnTheme" title="Đổi giao diện Sáng / Tối"></button>
      <button class="nav-btn" id="btnDevTools" title="DevTools (F12)">
        <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round"><polyline points="16 18 22 12 16 6"/><polyline points="8 6 2 12 8 18"/></svg>
      </button>
    </div>

    <!-- Bookmarks bar -->
    <div class="bookmarks-bar layer" id="bookmarksBar"></div>
  </div>

  <script>
    const ICONS = {
      lock: '<svg width="13" height="13" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.1" stroke-linecap="round" stroke-linejoin="round"><rect x="5" y="11" width="14" height="10" rx="2"/><path d="M8 11V7a4 4 0 0 1 8 0v4"/></svg>',
      search: '<svg width="13" height="13" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.2" stroke-linecap="round" stroke-linejoin="round"><circle cx="11" cy="11" r="7"/><line x1="21" y1="21" x2="16.65" y2="16.65"/></svg>',
      info: '<svg width="13" height="13" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.1" stroke-linecap="round" stroke-linejoin="round"><circle cx="12" cy="12" r="9"/><line x1="12" y1="16" x2="12" y2="12"/><line x1="12" y1="8" x2="12.01" y2="8"/></svg>',
      starOutline: '<svg width="15" height="15" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round"><polygon points="12 2 15.09 8.26 22 9.27 17 14.14 18.18 21.02 12 17.77 5.82 21.02 7 14.14 2 9.27 8.91 8.26 12 2"/></svg>',
      starFilled: '<svg width="15" height="15" viewBox="0 0 24 24" fill="currentColor" stroke="currentColor" stroke-width="1.5" stroke-linejoin="round"><polygon points="12 2 15.09 8.26 22 9.27 17 14.14 18.18 21.02 12 17.77 5.82 21.02 7 14.14 2 9.27 8.91 8.26 12 2"/></svg>',
      moon: '<svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round"><path d="M21 12.79A9 9 0 1 1 11.21 3 7 7 0 0 0 21 12.79z"/></svg>',
      sun: '<svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round"><circle cx="12" cy="12" r="4"/><path d="M12 2v2"/><path d="M12 20v2"/><path d="m4.93 4.93 1.41 1.41"/><path d="m17.66 17.66 1.41 1.41"/><path d="M2 12h2"/><path d="M20 12h2"/><path d="m6.34 17.66-1.41 1.41"/><path d="m19.07 4.93-1.41 1.41"/></svg>',
      close: '<svg width="12" height="12" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.3" stroke-linecap="round"><line x1="18" y1="6" x2="6" y2="18"/><line x1="6" y1="6" x2="18" y2="18"/></svg>',
      plus: '<svg width="15" height="15" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.2" stroke-linecap="round"><line x1="12" y1="5" x2="12" y2="19"/><line x1="5" y1="12" x2="19" y2="12"/></svg>',
      globe: '<svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8"><circle cx="12" cy="12" r="9"/><path d="M3 12h18"/><path d="M12 3a14 14 0 0 1 0 18"/><path d="M12 3a14 14 0 0 0 0 18"/></svg>',
      download: '<svg width="13" height="13" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.3" stroke-linecap="round" stroke-linejoin="round"><path d="M21 15v4a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2v-4"/><polyline points="7 10 12 15 17 10"/><line x1="12" y1="15" x2="12" y2="3"/></svg>',
      folder: '<svg width="14" height="14" viewBox="0 0 24 24" fill="currentColor"><path d="M10 4H4c-1.1 0-2 .9-2 2v12c0 1.1.9 2 2 2h16c1.1 0 2-.9 2-2V8c0-1.1-.9-2-2-2h-8l-2-2z"/></svg>'
    };

    function faviconUrl(rawUrl) {
      try {
        const u = new URL(rawUrl);
        if (u.protocol === 'http:' || u.protocol === 'https:') {
          return 'https://www.google.com/s2/favicons?domain=' + encodeURIComponent(u.hostname) + '&sz=32';
        }
      } catch (_) {}
      return null;
    }

    function send(payload) {
      if (window.ipc) {
        window.ipc.postMessage(JSON.stringify(payload));
      }
    }

    function attachDrag(el) {
      el.addEventListener('mousedown', (e) => {
        if (e.button === 0 && e.detail === 1) {
          send({ type: 'window_drag' });
        }
      });
      el.addEventListener('dblclick', (e) => {
        if (e.button === 0) {
          send({ type: 'window_toggle_maximize' });
        }
      });
    }

    const omnibox = document.getElementById('omnibox');
    const secIcon = document.getElementById('secIcon');
    const btnStar = document.getElementById('btnStar');
    const btnZoomReset = document.getElementById('btnZoomReset');
    const btnTheme = document.getElementById('btnTheme');
    const btnCwsInstall = document.getElementById('btnCwsInstall');
    const extBadge = document.getElementById('extBadge');
    const tabStrip = document.getElementById('tabStrip');
    const bookmarksBar = document.getElementById('bookmarksBar');

    attachDrag(document.getElementById('brandDrag'));
    document.getElementById('btnWinMin').onclick = () => send({ type: 'window_minimize' });
    document.getElementById('btnWinMax').onclick = () => send({ type: 'window_toggle_maximize' });
    document.getElementById('btnWinClose').onclick = () => send({ type: 'window_close' });

    let lastActiveTabId = null;
    let currentCwsExtId = null;
    let pendingFolderMoveUrl = null;
    let dragPayload = null;

    // Suppress WebView2 default context menu on Chrome UI (except text inputs)
    window.addEventListener('contextmenu', (e) => {
      if (e.target && (e.target.id === 'omnibox' || e.target.classList.contains('inline-folder-input'))) {
        return;
      }
      e.preventDefault();
    });

    bookmarksBar.addEventListener('contextmenu', (e) => {
      if (e.target === bookmarksBar) {
        e.preventDefault();
        send({ type: 'bar_context_menu' });
      }
    });

    window.__promptNewFolder = function(moveUrl) {
      pendingFolderMoveUrl = moveUrl || null;
      const form = document.getElementById('inlineFolderForm');
      const inp = document.getElementById('inlineFolderInput');
      if (form && inp) {
        form.classList.add('visible');
        inp.value = '';
        inp.focus();
      }
    };

    document.getElementById('btnBack').onclick = () => send({ type: 'back' });
    document.getElementById('btnForward').onclick = () => send({ type: 'forward' });
    document.getElementById('btnReload').onclick = () => send({ type: 'reload' });
    document.getElementById('btnHome').onclick = () => send({ type: 'navigate', input: 'rustchrome://newtab' });
    btnStar.onclick = () => send({ type: 'toggle_bookmark' });
    document.getElementById('btnZoomOut').onclick = () => send({ type: 'zoom_delta', delta: -0.1 });
    btnZoomReset.onclick = () => send({ type: 'zoom_reset' });
    document.getElementById('btnZoomIn').onclick = () => send({ type: 'zoom_delta', delta: 0.1 });
    document.getElementById('btnExtensions').onclick = () => send({ type: 'open_internal', page: 'rustchrome://extensions' });
    btnCwsInstall.onclick = () => {
      if (currentCwsExtId) {
        send({ type: 'install_extension_from_url', input: currentCwsExtId });
      }
    };
    document.getElementById('btnHistory').onclick = () => send({ type: 'open_internal', page: 'rustchrome://history' });
    document.getElementById('btnBookmarks').onclick = () => send({ type: 'open_internal', page: 'rustchrome://bookmarks' });
    btnTheme.onclick = () => send({ type: 'toggle_theme' });
    document.getElementById('btnDevTools').onclick = () => send({ type: 'toggle_devtools' });

    omnibox.addEventListener('keydown', (e) => {
      if (e.key === 'Enter') {
        e.preventDefault();
        send({ type: 'navigate', input: omnibox.value });
        omnibox.blur();
      } else if (e.key === 'Escape') {
        omnibox.blur();
      }
    });
    omnibox.addEventListener('focus', () => {
      setTimeout(() => omnibox.select(), 0);
    });

    window.__focusOmnibox = function() {
      omnibox.focus();
      omnibox.select();
    };

    window.__updateState = function(state) {
      // Dark Frost Glass is default when dark_mode is true; light mode adds .light
      document.body.classList.toggle('light', !state.dark_mode);
      btnTheme.innerHTML = state.dark_mode ? ICONS.sun : ICONS.moon;

      // Render tabs
      tabStrip.innerHTML = '';
      for (const tab of state.tabs) {
        const el = document.createElement('div');
        el.className = 'tab' + (tab.id === state.active_tab_id ? ' active' : '');
        el.title = tab.title + (tab.url ? '\n' + tab.url : '');
        el.onclick = () => send({ type: 'switch_tab', id: tab.id });
        el.onauxclick = (e) => {
          if (e.button === 1) {
            e.preventDefault();
            send({ type: 'close_tab', id: tab.id });
          }
        };

        const icon = document.createElement('div');
        icon.className = 'tab-icon';
        if (tab.is_loading) {
          icon.innerHTML = '<div class="spinner"></div>';
        } else {
          const fav = faviconUrl(tab.url);
          if (fav) {
            const img = document.createElement('img');
            img.src = fav;
            img.onerror = () => { icon.innerHTML = ICONS.globe; };
            icon.appendChild(img);
          } else {
            icon.innerHTML = ICONS.globe;
          }
        }

        const title = document.createElement('div');
        title.className = 'tab-title';
        title.textContent = tab.title || 'Tab mới';

        const closeBtn = document.createElement('button');
        closeBtn.className = 'tab-close';
        closeBtn.innerHTML = ICONS.close;
        closeBtn.title = 'Đóng tab (Ctrl+W)';
        closeBtn.onclick = (e) => {
          e.stopPropagation();
          send({ type: 'close_tab', id: tab.id });
        };

        el.appendChild(icon);
        el.appendChild(title);
        el.appendChild(closeBtn);
        tabStrip.appendChild(el);
      }

      const addBtn = document.createElement('button');
      addBtn.className = 'new-tab-btn';
      addBtn.innerHTML = ICONS.plus;
      addBtn.title = 'Tab mới (Ctrl+T)';
      addBtn.onclick = () => send({ type: 'new_tab', url: 'rustchrome://newtab' });
      tabStrip.appendChild(addBtn);

      const spacer = document.createElement('div');
      spacer.className = 'drag-spacer';
      attachDrag(spacer);
      tabStrip.appendChild(spacer);

      // Active tab info
      const active = state.tabs.find(t => t.id === state.active_tab_id);
      if (active) {
        const switched = lastActiveTabId !== active.id;
        lastActiveTabId = active.id;

        if (document.activeElement !== omnibox || switched) {
          omnibox.value = active.url === 'rustchrome://newtab' ? '' : active.url;
        }

        if (active.url.startsWith('https://')) {
          secIcon.innerHTML = ICONS.lock;
          secIcon.className = 'site-chip secure';
          secIcon.title = 'Kết nối an toàn (HTTPS)';
        } else if (active.url.startsWith('rustchrome://')) {
          secIcon.innerHTML = ICONS.search;
          secIcon.className = 'site-chip';
          secIcon.title = 'RustChrome';
        } else {
          secIcon.innerHTML = ICONS.info;
          secIcon.className = 'site-chip';
          secIcon.title = 'Kết nối không mã hóa';
        }

        btnStar.classList.toggle('active', !!state.is_bookmarked);
        btnStar.innerHTML = state.is_bookmarked ? ICONS.starFilled : ICONS.starOutline;
        btnZoomReset.textContent = Math.round((active.zoom || 1.0) * 100) + '%';
      }

      currentCwsExtId = state.cws_extension_id || null;
      btnCwsInstall.classList.toggle('visible', !!currentCwsExtId);
      btnCwsInstall.disabled = !!state.extension_installing;
      btnCwsInstall.innerHTML = state.extension_installing
        ? '<div class="spinner" style="border-color:rgba(255,255,255,0.35);border-top-color:#fff;width:12px;height:12px;"></div><span>Đang cài...</span>'
        : ICONS.download + '<span>Cài Extension</span>';

      const extCount = state.extension_count || 0;
      extBadge.textContent = extCount;
      extBadge.classList.toggle('visible', extCount > 0);

      // Bookmarks bar: Folders + Root bookmarks + Inline folder creator
      bookmarksBar.innerHTML = '';

      const inlineForm = document.createElement('form');
      inlineForm.id = 'inlineFolderForm';
      inlineForm.className = 'inline-folder-form';
      inlineForm.innerHTML = '<input id="inlineFolderInput" class="inline-folder-input" type="text" placeholder="Tên thư mục mới..." /><button class="inline-folder-ok" type="submit">Tạo</button><button class="inline-folder-cancel" type="button">&times;</button>';
      inlineForm.onsubmit = (e) => {
        e.preventDefault();
        const name = inlineForm.querySelector('#inlineFolderInput').value.trim();
        if (name) {
          send({ type: 'create_folder', name: name, move_url: pendingFolderMoveUrl });
        }
        pendingFolderMoveUrl = null;
        inlineForm.classList.remove('visible');
      };
      inlineForm.querySelector('.inline-folder-cancel').onclick = () => {
        pendingFolderMoveUrl = null;
        inlineForm.classList.remove('visible');
      };
      bookmarksBar.appendChild(inlineForm);

      const clearDropClasses = () => {
        bookmarksBar.querySelectorAll('.bm-item').forEach((el) => {
          el.classList.remove('drop-before', 'drop-after', 'drop-into-folder', 'dragging');
        });
      };

      const folders = state.bookmark_folders || [];
      for (const folderName of folders) {
        const fb = document.createElement('button');
        fb.className = 'bm-item bm-folder';
        fb.draggable = true;
        fb.title = 'Thư mục: ' + folderName + '\n(Kéo để sắp xếp, thả dấu trang vào đây, hoặc chuột phải)';
        fb.onclick = () => send({ type: 'open_folder_menu', folder: folderName });
        fb.oncontextmenu = (e) => {
          e.preventDefault();
          e.stopPropagation();
          send({ type: 'folder_context_menu', folder: folderName });
        };
        fb.ondragstart = (e) => {
          dragPayload = { kind: 'folder', name: folderName };
          fb.classList.add('dragging');
          e.dataTransfer.effectAllowed = 'move';
          e.dataTransfer.setData('text/plain', folderName);
        };
        fb.ondragover = (e) => {
          if (!dragPayload) return;
          e.preventDefault();
          fb.classList.remove('drop-before', 'drop-after', 'drop-into-folder');
          if (dragPayload.kind === 'bookmark') {
            fb.classList.add('drop-into-folder');
          } else if (dragPayload.kind === 'folder' && dragPayload.name !== folderName) {
            const rect = fb.getBoundingClientRect();
            const after = (e.clientX - rect.left) > rect.width / 2;
            fb.classList.add(after ? 'drop-after' : 'drop-before');
          }
        };
        fb.ondragleave = () => {
          fb.classList.remove('drop-before', 'drop-after', 'drop-into-folder');
        };
        fb.ondrop = (e) => {
          e.preventDefault();
          if (!dragPayload) return;
          const payload = dragPayload;
          dragPayload = null;
          const rect = fb.getBoundingClientRect();
          const after = (e.clientX - rect.left) > rect.width / 2;
          clearDropClasses();
          if (payload.kind === 'bookmark') {
            send({ type: 'move_bookmark_to_folder', url: payload.url, folder: folderName });
          } else if (payload.kind === 'folder' && payload.name !== folderName) {
            send({ type: 'reorder_folder', from_folder: payload.name, to_folder: folderName, after });
          }
        };
        fb.ondragend = () => {
          dragPayload = null;
          clearDropClasses();
        };
        fb.innerHTML = ICONS.folder + '<span class="bm-label"></span>';
        fb.querySelector('.bm-label').textContent = folderName;
        bookmarksBar.appendChild(fb);
      }

      for (const bm of state.bookmarks) {
        if (bm.folder) continue; // shown inside its folder dropdown
        const b = document.createElement('button');
        b.className = 'bm-item';
        b.draggable = true;
        b.title = bm.title + '\n' + bm.url + '\n(Kéo để di chuyển/thả vào thư mục, hoặc chuột phải)';
        b.onclick = () => send({ type: 'navigate', input: bm.url });
        b.oncontextmenu = (e) => {
          e.preventDefault();
          e.stopPropagation();
          send({ type: 'bookmark_context_menu', url: bm.url });
        };
        b.ondragstart = (e) => {
          dragPayload = { kind: 'bookmark', url: bm.url };
          b.classList.add('dragging');
          e.dataTransfer.effectAllowed = 'move';
          e.dataTransfer.setData('text/plain', bm.url);
        };
        b.ondragover = (e) => {
          if (!dragPayload || dragPayload.kind !== 'bookmark' || dragPayload.url === bm.url) return;
          e.preventDefault();
          const rect = b.getBoundingClientRect();
          const after = (e.clientX - rect.left) > rect.width / 2;
          b.classList.remove('drop-before', 'drop-after');
          b.classList.add(after ? 'drop-after' : 'drop-before');
        };
        b.ondragleave = () => {
          b.classList.remove('drop-before', 'drop-after');
        };
        b.ondrop = (e) => {
          e.preventDefault();
          if (!dragPayload || dragPayload.kind !== 'bookmark' || dragPayload.url === bm.url) return;
          const fromUrl = dragPayload.url;
          dragPayload = null;
          const rect = b.getBoundingClientRect();
          const after = (e.clientX - rect.left) > rect.width / 2;
          clearDropClasses();
          send({ type: 'reorder_bookmark', from_url: fromUrl, to_url: bm.url, after });
        };
        b.ondragend = () => {
          dragPayload = null;
          clearDropClasses();
        };

        const fav = faviconUrl(bm.url);
        if (fav) {
          const img = document.createElement('img');
          img.className = 'bm-favicon';
          img.draggable = false;
          img.src = fav;
          img.onerror = () => { img.style.display = 'none'; };
          b.appendChild(img);
        }

        const lbl = document.createElement('span');
        lbl.className = 'bm-label';
        lbl.textContent = bm.title;
        b.appendChild(lbl);
        bookmarksBar.appendChild(b);
      }
    };

    send({ type: 'ui_ready' });
  </script>
</body>
</html>"##
}
