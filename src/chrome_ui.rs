pub const CHROME_BAR_HEIGHT: u32 = 112;

pub fn chrome_ui_html() -> &'static str {
    r##"<!DOCTYPE html>
<html lang="vi">
<head>
<meta charset="UTF-8" />
<style>
  :root {
    --tab-strip-bg: #dee1e6;
    --toolbar-bg: #ffffff;
    --tab-active-bg: #ffffff;
    --tab-hover-bg: rgba(255, 255, 255, 0.55);
    --text-primary: #202124;
    --text-secondary: #5f6368;
    --omnibox-bg: #f1f3f4;
    --omnibox-focus-bg: #ffffff;
    --border-color: #dadce0;
    --btn-hover: rgba(60, 64, 67, 0.1);
    --accent: #1a73e8;
  }
  body.dark {
    --tab-strip-bg: #202124;
    --toolbar-bg: #35363a;
    --tab-active-bg: #35363a;
    --tab-hover-bg: rgba(255, 255, 255, 0.08);
    --text-primary: #e8eaed;
    --text-secondary: #9aa0a6;
    --omnibox-bg: #202124;
    --omnibox-focus-bg: #202124;
    --border-color: #4a4d52;
    --btn-hover: rgba(255, 255, 255, 0.12);
    --accent: #8ab4f8;
  }
  * { box-sizing: border-box; margin: 0; padding: 0; user-select: none; }
  html, body {
    width: 100%;
    height: 112px;
    overflow: hidden;
    font-family: 'Segoe UI', system-ui, -apple-system, sans-serif;
    background: var(--toolbar-bg);
    color: var(--text-primary);
  }

  /* Tab strip: 38px */
  .tab-strip {
    height: 38px;
    background: var(--tab-strip-bg);
    display: flex;
    align-items: flex-end;
    padding: 6px 8px 0 8px;
    gap: 4px;
    overflow-x: auto;
    scrollbar-width: none;
  }
  .tab-strip::-webkit-scrollbar { display: none; }

  .tab {
    height: 32px;
    min-width: 110px;
    max-width: 220px;
    flex: 1 1 180px;
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 0 10px 0 12px;
    border-radius: 10px 10px 0 0;
    background: transparent;
    color: var(--text-secondary);
    font-size: 12.5px;
    cursor: pointer;
    transition: background 0.12s ease;
    position: relative;
  }
  .tab:hover { background: var(--tab-hover-bg); }
  .tab.active {
    background: var(--tab-active-bg);
    color: var(--text-primary);
    font-weight: 500;
  }
  .tab-icon {
    width: 14px;
    height: 14px;
    flex-shrink: 0;
    display: flex;
    align-items: center;
    justify-content: center;
    font-size: 12px;
  }
  .spinner {
    width: 12px;
    height: 12px;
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
    width: 18px;
    height: 18px;
    border-radius: 50%;
    border: none;
    background: transparent;
    color: var(--text-secondary);
    font-size: 13px;
    line-height: 1;
    display: flex;
    align-items: center;
    justify-content: center;
    cursor: pointer;
    flex-shrink: 0;
  }
  .tab-close:hover {
    background: var(--btn-hover);
    color: var(--text-primary);
  }
  .new-tab-btn {
    width: 28px;
    height: 28px;
    margin-bottom: 2px;
    margin-left: 2px;
    border-radius: 50%;
    border: none;
    background: transparent;
    color: var(--text-primary);
    font-size: 18px;
    cursor: pointer;
    display: flex;
    align-items: center;
    justify-content: center;
    flex-shrink: 0;
  }
  .new-tab-btn:hover { background: var(--btn-hover); }

  /* Toolbar: 42px */
  .toolbar {
    height: 42px;
    background: var(--toolbar-bg);
    display: flex;
    align-items: center;
    padding: 0 8px;
    gap: 4px;
  }
  .nav-btn {
    width: 30px;
    height: 30px;
    border-radius: 50%;
    border: none;
    background: transparent;
    color: var(--text-primary);
    font-size: 15px;
    cursor: pointer;
    display: flex;
    align-items: center;
    justify-content: center;
    flex-shrink: 0;
  }
  .nav-btn:hover { background: var(--btn-hover); }

  .omnibox-wrap {
    flex: 1;
    height: 32px;
    background: var(--omnibox-bg);
    border-radius: 16px;
    border: 1.5px solid transparent;
    display: flex;
    align-items: center;
    padding: 0 8px 0 12px;
    gap: 8px;
    margin: 0 6px;
    transition: background 0.12s, border-color 0.12s;
  }
  .omnibox-wrap:focus-within {
    background: var(--omnibox-focus-bg);
    border-color: var(--accent);
    box-shadow: 0 1px 4px rgba(26, 115, 232, 0.25);
  }
  .security-icon {
    font-size: 12px;
    color: var(--text-secondary);
    flex-shrink: 0;
  }
  .security-icon.secure { color: #188038; }
  body.dark .security-icon.secure { color: #81c995; }

  #omnibox {
    flex: 1;
    border: none;
    background: transparent;
    color: var(--text-primary);
    font-size: 13.5px;
    outline: none;
    user-select: text;
  }
  .star-btn {
    width: 24px;
    height: 24px;
    border-radius: 50%;
    border: none;
    background: transparent;
    color: var(--text-secondary);
    font-size: 15px;
    cursor: pointer;
    display: flex;
    align-items: center;
    justify-content: center;
  }
  .star-btn:hover { background: var(--btn-hover); }
  .star-btn.active { color: #fbbc04; }

  .zoom-pill {
    font-size: 11px;
    padding: 2px 6px;
    border-radius: 10px;
    border: none;
    background: transparent;
    color: var(--text-secondary);
    cursor: pointer;
  }
  .zoom-pill:hover { background: var(--btn-hover); color: var(--text-primary); }

  /* Bookmarks bar: 32px */
  .bookmarks-bar {
    height: 32px;
    background: var(--toolbar-bg);
    border-bottom: 1px solid var(--border-color);
    display: flex;
    align-items: center;
    padding: 0 10px;
    gap: 4px;
    overflow-x: auto;
    scrollbar-width: none;
  }
  .bookmarks-bar::-webkit-scrollbar { display: none; }
  .bm-item {
    height: 24px;
    padding: 0 10px;
    border-radius: 12px;
    border: none;
    background: transparent;
    color: var(--text-primary);
    font-size: 12px;
    cursor: pointer;
    display: flex;
    align-items: center;
    gap: 5px;
    max-width: 160px;
    flex-shrink: 0;
  }
  .bm-item:hover { background: var(--btn-hover); }
  .bm-label {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
</style>
</head>
<body>
  <div class="tab-strip" id="tabStrip"></div>

  <div class="toolbar">
    <button class="nav-btn" id="btnBack" title="Quay lại (Alt+Left)">&#8592;</button>
    <button class="nav-btn" id="btnForward" title="Tiến tới (Alt+Right)">&#8594;</button>
    <button class="nav-btn" id="btnReload" title="Tải lại (Ctrl+R)">&#8635;</button>
    <button class="nav-btn" id="btnHome" title="Trang chủ / Tab mới">&#8962;</button>

    <div class="omnibox-wrap">
      <span class="security-icon" id="secIcon">&#128269;</span>
      <input id="omnibox" type="text" placeholder="Tìm kiếm trên Google hoặc nhập địa chỉ web" autocomplete="off" spellcheck="false" />
      <button class="star-btn" id="btnStar" title="Đánh dấu trang này (Ctrl+D)">&#9734;</button>
    </div>

    <button class="nav-btn" id="btnZoomOut" title="Thu nhỏ">-</button>
    <button class="zoom-pill" id="btnZoomReset" title="Đặt lại tỷ lệ 100%">100%</button>
    <button class="nav-btn" id="btnZoomIn" title="Phóng to">+</button>
    <button class="nav-btn" id="btnHistory" title="Lịch sử (Ctrl+H)">&#128339;</button>
    <button class="nav-btn" id="btnBookmarks" title="Quản lý dấu trang">&#9733;</button>
    <button class="nav-btn" id="btnTheme" title="Đổi giao diện Sáng / Tối">&#9789;</button>
    <button class="nav-btn" id="btnDevTools" title="DevTools (F12)">&lt;/&gt;</button>
  </div>

  <div class="bookmarks-bar" id="bookmarksBar"></div>

  <script>
    function send(payload) {
      if (window.ipc) {
        window.ipc.postMessage(JSON.stringify(payload));
      }
    }

    const omnibox = document.getElementById('omnibox');
    const secIcon = document.getElementById('secIcon');
    const btnStar = document.getElementById('btnStar');
    const btnZoomReset = document.getElementById('btnZoomReset');
    const btnTheme = document.getElementById('btnTheme');
    const tabStrip = document.getElementById('tabStrip');
    const bookmarksBar = document.getElementById('bookmarksBar');

    let lastActiveTabId = null;

    document.getElementById('btnBack').onclick = () => send({ type: 'back' });
    document.getElementById('btnForward').onclick = () => send({ type: 'forward' });
    document.getElementById('btnReload').onclick = () => send({ type: 'reload' });
    document.getElementById('btnHome').onclick = () => send({ type: 'navigate', input: 'rustchrome://newtab' });
    btnStar.onclick = () => send({ type: 'toggle_bookmark' });
    document.getElementById('btnZoomOut').onclick = () => send({ type: 'zoom_delta', delta: -0.1 });
    btnZoomReset.onclick = () => send({ type: 'zoom_reset' });
    document.getElementById('btnZoomIn').onclick = () => send({ type: 'zoom_delta', delta: 0.1 });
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
      document.body.classList.toggle('dark', !!state.dark_mode);
      btnTheme.innerHTML = state.dark_mode ? '&#9728;' : '&#9789;';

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
          icon.textContent = '🌐';
        }

        const title = document.createElement('div');
        title.className = 'tab-title';
        title.textContent = tab.title || 'Tab mới';

        const closeBtn = document.createElement('button');
        closeBtn.className = 'tab-close';
        closeBtn.innerHTML = '&times;';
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
      addBtn.textContent = '+';
      addBtn.title = 'Tab mới (Ctrl+T)';
      addBtn.onclick = () => send({ type: 'new_tab', url: 'rustchrome://newtab' });
      tabStrip.appendChild(addBtn);

      // Active tab info
      const active = state.tabs.find(t => t.id === state.active_tab_id);
      if (active) {
        const switched = lastActiveTabId !== active.id;
        lastActiveTabId = active.id;

        if (document.activeElement !== omnibox || switched) {
          omnibox.value = active.url === 'rustchrome://newtab' ? '' : active.url;
        }

        if (active.url.startsWith('https://')) {
          secIcon.innerHTML = '&#128274;';
          secIcon.className = 'security-icon secure';
          secIcon.title = 'Kết nối an toàn (HTTPS)';
        } else if (active.url.startsWith('rustchrome://')) {
          secIcon.innerHTML = '&#128269;';
          secIcon.className = 'security-icon';
          secIcon.title = 'RustChrome';
        } else {
          secIcon.innerHTML = '&#9432;';
          secIcon.className = 'security-icon';
          secIcon.title = 'Kết nối không mã hóa';
        }

        btnStar.classList.toggle('active', !!state.is_bookmarked);
        btnStar.innerHTML = state.is_bookmarked ? '&#9733;' : '&#9734;';
        btnZoomReset.textContent = Math.round((active.zoom || 1.0) * 100) + '%';
      }

      // Render bookmarks bar
      bookmarksBar.innerHTML = '';
      for (const bm of state.bookmarks) {
        const b = document.createElement('button');
        b.className = 'bm-item';
        b.title = bm.title + '\n' + bm.url;
        b.onclick = () => send({ type: 'navigate', input: bm.url });
        b.innerHTML = '<span>★</span><span class="bm-label"></span>';
        b.querySelector('.bm-label').textContent = bm.title;
        bookmarksBar.appendChild(b);
      }
    };

    // Signal ready to Rust
    send({ type: 'ui_ready' });
  </script>
</body>
</html>"##
}
