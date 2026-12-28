use crate::extensions::ExtensionInfo;
use crate::storage::{Bookmark, HistoryEntry, SyncConfig};

fn escape_html(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#39;")
}

fn favicon_url(raw_url: &str) -> String {
    if let Ok(parsed) = url::Url::parse(raw_url) {
        if let Some(host) = parsed.host_str() {
            let encoded: String = url::form_urlencoded::byte_serialize(host.as_bytes()).collect();
            return format!("https://www.google.com/s2/favicons?domain={encoded}&sz=64");
        }
    }
    String::new()
}

fn theme_vars(dark_mode: bool) -> &'static str {
    if dark_mode {
        r##"
    --bg: #0b0e15;
    --bg-ambient: radial-gradient(ellipse 70% 50% at 50% -10%, rgba(56, 130, 246, 0.2), transparent 65%),
                  radial-gradient(ellipse 45% 40% at 85% 95%, rgba(99, 102, 241, 0.12), transparent 65%);
    --surface: rgba(20, 26, 39, 0.78);
    --surface-solid: #141a27;
    --surface-hover: rgba(124, 179, 255, 0.09);
    --input-bg: rgba(10, 13, 21, 0.82);
    --border: rgba(168, 206, 255, 0.14);
    --border-strong: rgba(168, 206, 255, 0.26);
    --text: #eef4ff;
    --muted: #8f9db6;
    --accent: #7cb3ff;
    --accent-solid: #2563eb;
    --accent-glow: rgba(124, 179, 255, 0.25);
    --ok: #6ee7a8;
    --danger: #f87171;
    --kbd-bg: rgba(255, 255, 255, 0.07);
"##
    } else {
        r##"
    --bg: #f1f5fc;
    --bg-ambient: radial-gradient(ellipse 70% 50% at 50% -10%, rgba(59, 130, 246, 0.14), transparent 65%),
                  radial-gradient(ellipse 45% 40% at 85% 95%, rgba(99, 102, 241, 0.08), transparent 65%);
    --surface: rgba(255, 255, 255, 0.86);
    --surface-solid: #ffffff;
    --surface-hover: rgba(26, 104, 235, 0.065);
    --input-bg: #ffffff;
    --border: rgba(15, 65, 160, 0.13);
    --border-strong: rgba(15, 65, 160, 0.24);
    --text: #141b29;
    --muted: #5a6880;
    --accent: #1a68eb;
    --accent-solid: #1a68eb;
    --accent-glow: rgba(26, 104, 235, 0.18);
    --ok: #15803d;
    --danger: #dc2626;
    --kbd-bg: rgba(15, 45, 95, 0.06);
"##
    }
}

pub fn new_tab_html(bookmarks: &[Bookmark], dark_mode: bool) -> String {
    let shortcuts_html: String = bookmarks
        .iter()
        .take(10)
        .map(|b| {
            let title = escape_html(&b.title);
            let url = escape_html(&b.url);
            let fav = favicon_url(&b.url);
            let initial = b
                .title
                .chars()
                .next()
                .unwrap_or('W')
                .to_uppercase()
                .to_string();
            let icon_inner = if !fav.is_empty() {
                format!(
                    r#"<img src="{fav}" alt="" onerror="this.style.display='none';this.nextElementSibling.style.display='flex'" /><span class="fallback" style="display:none">{initial}</span>"#
                )
            } else {
                format!(r#"<span class="fallback">{initial}</span>"#)
            };
            format!(
                r#"<a class="shortcut" href="{url}" title="{title}">
                    <div class="shortcut-icon">{icon_inner}</div>
                    <div class="shortcut-label">{title}</div>
                </a>"#
            )
        })
        .collect();

    let vars = theme_vars(dark_mode);

    format!(
        r##"<!DOCTYPE html>
<html lang="vi">
<head>
<meta charset="UTF-8" />
<meta name="viewport" content="width=device-width, initial-scale=1.0" />
<title>Tab mới</title>
<style>
  :root {{{vars}}}
  * {{ box-sizing: border-box; margin: 0; padding: 0; }}
  body {{
    font-family: 'Segoe UI Variable Text', 'Segoe UI', system-ui, -apple-system, sans-serif;
    background-color: var(--bg);
    background-image: var(--bg-ambient);
    background-attachment: fixed;
    color: var(--text);
    min-height: 100vh;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    padding: 40px 20px 32px;
    -webkit-font-smoothing: antialiased;
  }}

  .top-links {{
    position: fixed;
    top: 18px;
    right: 22px;
    display: flex;
    gap: 8px;
    z-index: 10;
  }}
  .top-pill {{
    height: 34px;
    padding: 0 14px;
    border-radius: 17px;
    border: 1px solid var(--border);
    background: var(--surface);
    backdrop-filter: blur(12px);
    color: var(--text);
    font-size: 12.5px;
    font-weight: 500;
    cursor: pointer;
    display: flex;
    align-items: center;
    gap: 7px;
    transition: background 0.15s, border-color 0.15s, transform 0.12s;
  }}
  .top-pill svg {{ color: var(--muted); transition: color 0.15s; }}
  .top-pill:hover {{
    background: var(--surface-hover);
    border-color: var(--border-strong);
    transform: translateY(-1px);
  }}
  .top-pill:hover svg {{ color: var(--accent); }}

  .hero {{
    display: flex;
    flex-direction: column;
    align-items: center;
    margin-bottom: 26px;
    user-select: none;
  }}
  .clock {{
    font-size: 56px;
    font-weight: 700;
    letter-spacing: -2px;
    line-height: 1.05;
    background: linear-gradient(135deg, var(--text) 25%, var(--accent) 100%);
    -webkit-background-clip: text;
    -webkit-text-fill-color: transparent;
    margin-bottom: 6px;
  }}
  .greeting {{
    font-size: 14px;
    color: var(--muted);
    font-weight: 500;
    display: flex;
    align-items: center;
    gap: 8px;
  }}
  .brand-badge {{
    display: inline-flex;
    align-items: center;
    gap: 5px;
    padding: 2px 9px;
    border-radius: 999px;
    background: var(--surface);
    border: 1px solid var(--border);
    font-size: 11.5px;
    font-weight: 600;
    color: var(--accent);
  }}

  .search-form {{
    width: 100%;
    max-width: 620px;
    position: relative;
    margin-bottom: 34px;
  }}
  .search-input {{
    width: 100%;
    height: 54px;
    padding: 0 56px 0 52px;
    border-radius: 27px;
    border: 1px solid var(--border-strong);
    background: var(--surface);
    backdrop-filter: blur(16px);
    color: var(--text);
    font-size: 15.5px;
    outline: none;
    box-shadow: 0 10px 30px rgba(0, 0, 0, 0.16);
    transition: box-shadow 0.18s ease, border-color 0.18s ease, background 0.18s ease;
  }}
  .search-input::placeholder {{ color: var(--muted); }}
  .search-input:focus {{
    background: var(--input-bg);
    box-shadow: 0 12px 34px rgba(0, 0, 0, 0.22), 0 0 0 3px var(--accent-glow);
    border-color: var(--accent);
  }}
  .search-icon {{
    position: absolute;
    left: 20px;
    top: 50%;
    transform: translateY(-50%);
    color: var(--muted);
    pointer-events: none;
  }}
  .search-go {{
    position: absolute;
    right: 8px;
    top: 50%;
    transform: translateY(-50%);
    width: 38px;
    height: 38px;
    border-radius: 50%;
    border: none;
    background: var(--accent-solid);
    color: #ffffff;
    display: flex;
    align-items: center;
    justify-content: center;
    cursor: pointer;
    box-shadow: 0 3px 12px var(--accent-glow);
    transition: filter 0.15s, transform 0.12s;
  }}
  .search-go:hover {{ filter: brightness(1.12); transform: translateY(-50%) scale(1.04); }}
  .search-go:active {{ transform: translateY(-50%) scale(0.95); }}

  .shortcuts {{
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(104px, 114px));
    gap: 12px;
    justify-content: center;
    width: 100%;
    max-width: 640px;
  }}
  .shortcut {{
    display: flex;
    flex-direction: column;
    align-items: center;
    padding: 15px 10px 13px;
    border-radius: 16px;
    border: 1px solid var(--border);
    background: var(--surface);
    backdrop-filter: blur(10px);
    text-decoration: none;
    color: var(--text);
    transition: background 0.16s ease, border-color 0.16s ease, transform 0.16s ease, box-shadow 0.16s ease;
  }}
  .shortcut:hover {{
    background: var(--surface-hover);
    border-color: var(--border-strong);
    transform: translateY(-3px);
    box-shadow: 0 10px 24px rgba(0, 0, 0, 0.16);
  }}
  .shortcut-icon {{
    width: 48px;
    height: 48px;
    border-radius: 14px;
    background: var(--input-bg);
    border: 1px solid var(--border);
    display: flex;
    align-items: center;
    justify-content: center;
    margin-bottom: 10px;
    overflow: hidden;
  }}
  .shortcut-icon img {{
    width: 26px;
    height: 26px;
    object-fit: contain;
    border-radius: 4px;
  }}
  .shortcut-icon .fallback {{
    font-size: 20px;
    font-weight: 700;
    color: var(--accent);
    align-items: center;
    justify-content: center;
  }}
  .shortcut-label {{
    font-size: 12.5px;
    font-weight: 500;
    max-width: 96px;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }}

  .footer-hint {{
    margin-top: 44px;
    display: flex;
    flex-wrap: wrap;
    justify-content: center;
    gap: 14px;
    font-size: 12px;
    color: var(--muted);
  }}
  .hint-item {{
    display: inline-flex;
    align-items: center;
    gap: 5px;
  }}
  kbd {{
    font-family: inherit;
    font-size: 11px;
    font-weight: 600;
    padding: 2px 6px;
    border-radius: 6px;
    background: var(--kbd-bg);
    border: 1px solid var(--border);
    color: var(--text);
  }}
</style>
</head>
<body>
  <div class="top-links">
    <button class="top-pill" onclick="openPage('rustchrome://extensions')">
      <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M19.439 7.85c-.049.322.059.648.289.878l1.568 1.568c.47.47.706 1.087.706 1.704s-.235 1.233-.706 1.704l-1.611 1.611a.98.98 0 0 1-.837.276c-.47-.07-.802-.48-.968-.925a2.501 2.501 0 1 0-3.214 3.214c.446.166.855.497.925.968a.979.979 0 0 1-.276.837l-1.61 1.61a2.404 2.404 0 0 1-1.705.707 2.402 2.402 0 0 1-1.704-.706l-1.568-1.568a1.026 1.026 0 0 0-.877-.29c-.493.074-.84.504-1.02.968a2.5 2.5 0 1 1-3.237-3.237c.464-.18.894-.527.967-1.02a1.026 1.026 0 0 0-.289-.877l-1.568-1.568A2.402 2.402 0 0 1 1.998 12c0-.617.236-1.234.706-1.704L4.315 8.685a.98.98 0 0 1 .837-.276c.47.07.802.48.968.925a2.501 2.501 0 1 0 3.214-3.214c-.446-.166-.855-.497-.925-.968a.979.979 0 0 1 .276-.837l1.61-1.61a2.404 2.404 0 0 1 1.705-.707 2.402 2.402 0 0 1 1.704.706l1.568 1.568c.23.23.556.338.877.29.493-.074.84-.504 1.02-.968a2.5 2.5 0 1 1 3.237 3.237c-.464.18-.894.527-.967 1.02Z"/></svg>
      <span>Tiện ích</span>
    </button>
    <button class="top-pill" onclick="openPage('rustchrome://bookmarks')">
      <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="m19 21-7-4-7 4V5a2 2 0 0 1 2-2h10a2 2 0 0 1 2 2z"/></svg>
      <span>Dấu trang</span>
    </button>
    <button class="top-pill" onclick="openPage('rustchrome://history')">
      <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><circle cx="12" cy="12" r="9"/><polyline points="12 7 12 12 15.5 14"/></svg>
      <span>Lịch sử</span>
    </button>
  </div>

  <div class="hero">
    <div class="clock" id="clock">--:--</div>
    <div class="greeting">
      <span id="greetText">Chào mừng trở lại</span>
      <span class="brand-badge">RustChrome</span>
    </div>
  </div>

  <form class="search-form" id="searchForm">
    <svg class="search-icon" width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.2" stroke-linecap="round" stroke-linejoin="round">
      <circle cx="11" cy="11" r="8"></circle>
      <line x1="21" y1="21" x2="16.65" y2="16.65"></line>
    </svg>
    <input id="q" class="search-input" type="text" placeholder="Tìm kiếm trên Google hoặc nhập địa chỉ web..." autocomplete="off" />
    <button class="search-go" type="submit" title="Tìm kiếm">
      <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.4" stroke-linecap="round" stroke-linejoin="round"><path d="M5 12h14"/><path d="m12 5 7 7-7 7"/></svg>
    </button>
  </form>

  <div class="shortcuts">
    {shortcuts_html}
  </div>

  <div class="footer-hint">
    <span class="hint-item"><kbd>Ctrl+T</kbd> Tab mới</span>
    <span class="hint-item"><kbd>Ctrl+W</kbd> Đóng tab</span>
    <span class="hint-item"><kbd>Ctrl+L</kbd> Thanh địa chỉ</span>
    <span class="hint-item"><kbd>Ctrl+D</kbd> Dấu trang</span>
    <span class="hint-item"><kbd>F12</kbd> DevTools</span>
  </div>

  <script>
    function updateClock() {{
      var now = new Date();
      var hh = String(now.getHours()).padStart(2, '0');
      var mm = String(now.getMinutes()).padStart(2, '0');
      document.getElementById('clock').textContent = hh + ':' + mm;
      var h = now.getHours();
      var g = h < 12 ? 'Chào buổi sáng' : (h < 18 ? 'Chào buổi chiều' : 'Chào buổi tối');
      var days = ['Chủ Nhật', 'Thứ Hai', 'Thứ Ba', 'Thứ Tư', 'Thứ Năm', 'Thứ Sáu', 'Thứ Bảy'];
      var dateStr = days[now.getDay()] + ', ' + now.getDate() + '/' + (now.getMonth() + 1);
      document.getElementById('greetText').textContent = g + ' • ' + dateStr;
    }}
    updateClock();
    setInterval(updateClock, 15000);

    function openPage(page) {{
      if (window.ipc) window.ipc.postMessage(JSON.stringify({{ type: 'open_internal', page: page }}));
    }}
    document.getElementById('searchForm').addEventListener('submit', function(e) {{
      e.preventDefault();
      var val = document.getElementById('q').value.trim();
      if (!val) return;
      if (window.ipc) {{
        window.ipc.postMessage(JSON.stringify({{ type: 'content_navigate', input: val }}));
      }}
    }});
  </script>
</body>
</html>"##
    )
}

pub fn incognito_tab_html() -> String {
    r##"<!DOCTYPE html>
<html lang="vi">
<head>
<meta charset="UTF-8" />
<meta name="viewport" content="width=device-width, initial-scale=1.0" />
<title>Tab ẩn danh</title>
<style>
  * { box-sizing: border-box; margin: 0; padding: 0; }
  body {
    font-family: 'Segoe UI Variable Text', 'Segoe UI', system-ui, -apple-system, sans-serif;
    background-color: #0d0b14;
    background-image:
      radial-gradient(ellipse 65% 48% at 50% -10%, rgba(168, 85, 247, 0.22), transparent 65%),
      radial-gradient(ellipse 45% 40% at 85% 95%, rgba(99, 102, 241, 0.14), transparent 65%);
    background-attachment: fixed;
    color: #f3effc;
    min-height: 100vh;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    padding: 40px 20px;
    -webkit-font-smoothing: antialiased;
  }
  .badge {
    width: 72px;
    height: 72px;
    border-radius: 50%;
    background: rgba(168, 85, 247, 0.14);
    border: 1px solid rgba(192, 132, 252, 0.32);
    color: #c084fc;
    display: flex;
    align-items: center;
    justify-content: center;
    margin-bottom: 18px;
    box-shadow: 0 8px 28px rgba(168, 85, 247, 0.22);
  }
  h1 {
    font-size: 26px;
    font-weight: 700;
    letter-spacing: -0.5px;
    margin-bottom: 8px;
  }
  .subtitle {
    font-size: 14px;
    color: #a99ec2;
    max-width: 520px;
    text-align: center;
    line-height: 1.6;
    margin-bottom: 28px;
  }
  .search-form {
    width: 100%;
    max-width: 580px;
    position: relative;
    margin-bottom: 30px;
  }
  .search-input {
    width: 100%;
    height: 50px;
    padding: 0 54px 0 48px;
    border-radius: 25px;
    border: 1px solid rgba(192, 132, 252, 0.28);
    background: rgba(24, 19, 38, 0.85);
    color: #f3effc;
    font-size: 15px;
    outline: none;
    box-shadow: 0 10px 28px rgba(0, 0, 0, 0.28);
    transition: border-color 0.16s, box-shadow 0.16s;
  }
  .search-input::placeholder { color: #8c82a6; }
  .search-input:focus {
    border-color: #c084fc;
    box-shadow: 0 12px 32px rgba(0, 0, 0, 0.34), 0 0 0 3px rgba(192, 132, 252, 0.22);
  }
  .search-icon {
    position: absolute;
    left: 18px;
    top: 50%;
    transform: translateY(-50%);
    color: #a99ec2;
    pointer-events: none;
  }
  .search-go {
    position: absolute;
    right: 7px;
    top: 50%;
    transform: translateY(-50%);
    width: 36px;
    height: 36px;
    border-radius: 50%;
    border: none;
    background: #9333ea;
    color: #ffffff;
    display: flex;
    align-items: center;
    justify-content: center;
    cursor: pointer;
    transition: filter 0.14s;
  }
  .search-go:hover { filter: brightness(1.15); }

  .cards {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(230px, 1fr));
    gap: 14px;
    width: 100%;
    max-width: 580px;
  }
  .card {
    background: rgba(24, 19, 38, 0.72);
    border: 1px solid rgba(192, 132, 252, 0.16);
    border-radius: 14px;
    padding: 16px 18px;
  }
  .card h2 {
    font-size: 13px;
    font-weight: 600;
    color: #d8b4fe;
    margin-bottom: 8px;
  }
  .card ul {
    list-style: none;
    display: flex;
    flex-direction: column;
    gap: 6px;
    font-size: 12.5px;
    color: #a99ec2;
    line-height: 1.45;
  }
  .card li::before {
    content: "• ";
    color: #c084fc;
  }
  .hint {
    margin-top: 26px;
    font-size: 12px;
    color: #8c82a6;
  }
  kbd {
    font-family: inherit;
    font-size: 11px;
    font-weight: 600;
    padding: 2px 6px;
    border-radius: 6px;
    background: rgba(192, 132, 252, 0.12);
    border: 1px solid rgba(192, 132, 252, 0.24);
    color: #f3effc;
  }
</style>
</head>
<body>
  <div class="badge">
    <svg width="36" height="36" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round">
      <path d="M3 11h18"/>
      <path d="M5 11l2-6h10l2 6"/>
      <circle cx="8" cy="16" r="2.6"/>
      <circle cx="16" cy="16" r="2.6"/>
      <path d="M10.6 16h2.8"/>
    </svg>
  </div>
  <h1>Bạn đang duyệt web ở chế độ Ẩn danh</h1>
  <p class="subtitle">
    Tab này dùng phiên duyệt web riêng tư (WebView2 InPrivate) tách biệt hoàn toàn với các tab thường.
  </p>

  <form class="search-form" id="searchForm">
    <svg class="search-icon" width="17" height="17" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.2" stroke-linecap="round" stroke-linejoin="round">
      <circle cx="11" cy="11" r="8"></circle>
      <line x1="21" y1="21" x2="16.65" y2="16.65"></line>
    </svg>
    <input id="q" class="search-input" type="text" placeholder="Tìm kiếm riêng tư trên Google hoặc nhập địa chỉ web..." autocomplete="off" />
    <button class="search-go" type="submit" title="Tìm kiếm">
      <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.4" stroke-linecap="round" stroke-linejoin="round"><path d="M5 12h14"/><path d="m12 5 7 7-7 7"/></svg>
    </button>
  </form>

  <div class="cards">
    <div class="card">
      <h2>RustChrome sẽ KHÔNG lưu:</h2>
      <ul>
        <li>Lịch sử duyệt web &amp; từ khóa tìm kiếm</li>
        <li>Cookie, phiên đăng nhập và bộ nhớ đệm</li>
        <li>Dữ liệu trang web sau khi đóng tab ẩn danh</li>
      </ul>
    </div>
    <div class="card">
      <h2>Lưu ý riêng tư:</h2>
      <ul>
        <li>Các trang web bạn truy cập vẫn thấy địa chỉ IP</li>
        <li>Dấu trang bạn chủ động lưu vẫn được giữ lại</li>
        <li>Mọi link mở từ tab này cũng tự động ẩn danh</li>
      </ul>
    </div>
  </div>

  <div class="hint">Phím tắt mở nhanh: <kbd>Ctrl+Shift+N</kbd> Tab ẩn danh mới &bull; <kbd>Ctrl+W</kbd> Đóng tab</div>

  <script>
    document.getElementById('searchForm').addEventListener('submit', function(e) {
      e.preventDefault();
      var val = document.getElementById('q').value.trim();
      if (!val) return;
      if (window.ipc) {
        window.ipc.postMessage(JSON.stringify({ type: 'content_navigate', input: val }));
      }
    });
  </script>
</body>
</html>"##.to_string()
}

pub fn history_html(history: &[HistoryEntry], dark_mode: bool) -> String {
    let vars = theme_vars(dark_mode);
    let total = history.len();

    let rows: String = if history.is_empty() {
        r#"<div class="empty">Chưa có lịch sử duyệt web nào.</div>"#.to_string()
    } else {
        history
            .iter()
            .map(|h| {
                let title = escape_html(&h.title);
                let url = escape_html(&h.url);
                let fav = favicon_url(&h.url);
                format!(
                    r#"<a class="item" href="{url}" data-search="{title} {url}">
                        <div class="fav-box"><img class="fav" src="{fav}" alt="" onerror="this.style.visibility='hidden'" /></div>
                        <div class="meta">
                          <div class="item-title">{title}</div>
                          <div class="item-url">{url}</div>
                        </div>
                        <svg class="arrow" width="15" height="15" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="m9 18 6-6-6-6"/></svg>
                    </a>"#
                )
            })
            .collect()
    };

    format!(
        r##"<!DOCTYPE html>
<html lang="vi">
<head>
<meta charset="UTF-8" />
<title>Lịch sử duyệt web</title>
<style>
  :root {{{vars}}}
  * {{ box-sizing: border-box; margin: 0; padding: 0; }}
  body {{
    font-family: 'Segoe UI Variable Text', 'Segoe UI', system-ui, sans-serif;
    background-color: var(--bg);
    background-image: var(--bg-ambient);
    background-attachment: fixed;
    color: var(--text);
    padding: 32px 24px;
    min-height: 100vh;
    -webkit-font-smoothing: antialiased;
  }}
  .container {{ max-width: 880px; margin: 0 auto; }}
  .header {{
    display: flex;
    align-items: center;
    justify-content: space-between;
    flex-wrap: wrap;
    gap: 14px;
    margin-bottom: 22px;
  }}
  .title-wrap {{ display: flex; align-items: center; gap: 10px; }}
  h1 {{ font-size: 24px; font-weight: 700; letter-spacing: -0.4px; }}
  .count-pill {{
    padding: 3px 10px;
    border-radius: 999px;
    background: var(--surface);
    border: 1px solid var(--border);
    color: var(--muted);
    font-size: 12px;
    font-weight: 600;
  }}
  .controls {{ display: flex; gap: 10px; align-items: center; }}
  .filter {{
    height: 38px;
    width: 270px;
    padding: 0 15px;
    border-radius: 19px;
    border: 1px solid var(--border);
    background: var(--input-bg);
    color: var(--text);
    font-size: 13px;
    outline: none;
    transition: border-color 0.15s, box-shadow 0.15s;
  }}
  .filter:focus {{
    border-color: var(--accent);
    box-shadow: 0 0 0 3px var(--accent-glow);
  }}
  .btn {{
    height: 38px;
    background: rgba(239, 68, 68, 0.14);
    color: var(--danger);
    border: 1px solid rgba(239, 68, 68, 0.3);
    border-radius: 19px;
    padding: 0 16px;
    font-size: 13px;
    font-weight: 600;
    cursor: pointer;
    transition: background 0.15s, color 0.15s;
  }}
  .btn:hover {{ background: #dc2626; color: #ffffff; border-color: #dc2626; }}
  .list {{
    background: var(--surface);
    backdrop-filter: blur(12px);
    border: 1px solid var(--border);
    border-radius: 16px;
    overflow: hidden;
    box-shadow: 0 8px 28px rgba(0, 0, 0, 0.14);
  }}
  .item {{
    display: flex;
    align-items: center;
    gap: 14px;
    padding: 13px 18px;
    border-bottom: 1px solid var(--border);
    text-decoration: none;
    color: var(--text);
    transition: background 0.13s;
  }}
  .item:last-child {{ border-bottom: none; }}
  .item:hover {{ background: var(--surface-hover); }}
  .fav-box {{
    width: 32px;
    height: 32px;
    border-radius: 9px;
    background: var(--input-bg);
    border: 1px solid var(--border);
    display: flex;
    align-items: center;
    justify-content: center;
    flex-shrink: 0;
  }}
  .fav {{ width: 16px; height: 16px; border-radius: 3px; }}
  .meta {{ min-width: 0; flex: 1; }}
  .item-title {{ font-size: 14px; font-weight: 500; margin-bottom: 2px; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }}
  .item-url {{ font-size: 12px; color: var(--muted); overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }}
  .arrow {{ color: var(--muted); opacity: 0; transform: translateX(-4px); transition: opacity 0.14s, transform 0.14s; flex-shrink: 0; }}
  .item:hover .arrow {{ opacity: 1; transform: translateX(0); color: var(--accent); }}
  .empty {{ padding: 48px; text-align: center; color: var(--muted); font-size: 14px; }}
</style>
</head>
<body>
  <div class="container">
    <div class="header">
      <div class="title-wrap">
        <h1>Lịch sử duyệt web</h1>
        <span class="count-pill">{total} mục</span>
      </div>
      <div class="controls">
        <input id="filter" class="filter" type="text" placeholder="Tìm trong lịch sử..." />
        <button class="btn" onclick="if(window.ipc) window.ipc.postMessage(JSON.stringify({{type:'clear_history'}}))">Xóa lịch sử</button>
      </div>
    </div>
    <div class="list" id="list">{rows}</div>
  </div>
  <script>
    document.getElementById('filter').addEventListener('input', function(e) {{
      var q = e.target.value.toLowerCase();
      document.querySelectorAll('.item').forEach(function(el) {{
        el.style.display = (el.getAttribute('data-search') || '').toLowerCase().includes(q) ? 'flex' : 'none';
      }});
    }});
  </script>
</body>
</html>"##
    )
}

pub fn bookmarks_html(
    bookmarks: &[Bookmark],
    folders: &[String],
    sync_cfg: &SyncConfig,
    sync_status: Option<&str>,
    sync_is_error: bool,
    dark_mode: bool,
) -> String {
    let vars = theme_vars(dark_mode);
    let total = bookmarks.len();
    let sync_url_val = escape_html(&sync_cfg.url);
    let sync_secret_val = escape_html(&sync_cfg.secret);
    let auto_sync_checked = if sync_cfg.auto_sync { "checked" } else { "" };
    let sync_banner = match sync_status {
        Some(msg) if !msg.is_empty() => {
            let escaped = escape_html(msg);
            let cls = if sync_is_error { "sync-status error" } else { "sync-status ok" };
            format!(r#"<div class="{cls}">{escaped}</div>"#)
        }
        _ => String::new(),
    };

    let folder_chips: String = folders
        .iter()
        .map(|f| {
            let fe = escape_html(f);
            let fjs = serde_json::to_string(f).unwrap_or_else(|_| "\"\"".into());
            let count = bookmarks.iter().filter(|b| b.folder.as_deref() == Some(f.as_str())).count();
            format!(
                r#"<div class="folder-chip"><span class="folder-dot"></span><span>{fe}</span><span class="chip-cnt">{count}</span><button class="chip-del" onclick='delFolder({fjs})' title="Xóa thư mục">&times;</button></div>"#
            )
        })
        .collect();

    let rows: String = if bookmarks.is_empty() {
        r#"<div class="empty">Chưa có dấu trang nào. Nhấn biểu tượng ngôi sao trên thanh địa chỉ để lưu trang.</div>"#.to_string()
    } else {
        bookmarks
            .iter()
            .map(|b| {
                let title = escape_html(&b.title);
                let url = escape_html(&b.url);
                let fav = favicon_url(&b.url);
                let url_js = serde_json::to_string(&b.url).unwrap_or_else(|_| "\"\"".into());
                let mut opts = String::from(r#"<option value="">Thanh dấu trang</option>"#);
                for f in folders {
                    let fe = escape_html(f);
                    let sel = if b.folder.as_deref() == Some(f.as_str()) { " selected" } else { "" };
                    opts.push_str(&format!(r#"<option value="{fe}"{sel}>{fe}</option>"#));
                }
                format!(
                    r#"<div class="row" data-search="{title} {url}">
                        <a class="item" href="{url}">
                            <div class="fav-box"><img class="fav" src="{fav}" alt="" onerror="this.style.visibility='hidden'" /></div>
                            <div class="meta">
                              <div class="item-title">{title}</div>
                              <div class="item-url">{url}</div>
                            </div>
                        </a>
                        <select class="folder-sel" onchange='moveBm({url_js}, this.value)'>{opts}</select>
                        <button class="del-btn" onclick='removeBm({url_js})' title="Xóa dấu trang">Xóa</button>
                    </div>"#
                )
            })
            .collect()
    };

    format!(
        r##"<!DOCTYPE html>
<html lang="vi">
<head>
<meta charset="UTF-8" />
<title>Trình quản lý dấu trang</title>
<style>
  :root {{{vars}}}
  * {{ box-sizing: border-box; margin: 0; padding: 0; }}
  body {{
    font-family: 'Segoe UI Variable Text', 'Segoe UI', system-ui, sans-serif;
    background-color: var(--bg);
    background-image: var(--bg-ambient);
    background-attachment: fixed;
    color: var(--text);
    padding: 32px 24px;
    min-height: 100vh;
    -webkit-font-smoothing: antialiased;
  }}
  .container {{ max-width: 900px; margin: 0 auto; }}
  .header {{
    display: flex;
    align-items: center;
    justify-content: space-between;
    flex-wrap: wrap;
    gap: 14px;
    margin-bottom: 18px;
  }}
  .title-wrap {{ display: flex; align-items: center; gap: 10px; }}
  h1 {{ font-size: 24px; font-weight: 700; letter-spacing: -0.4px; }}
  .count-pill {{
    padding: 3px 10px;
    border-radius: 999px;
    background: var(--surface);
    border: 1px solid var(--border);
    color: var(--muted);
    font-size: 12px;
    font-weight: 600;
  }}
  .filter {{
    height: 36px;
    width: 240px;
    padding: 0 14px;
    border-radius: 18px;
    border: 1px solid var(--border);
    background: var(--input-bg);
    color: var(--text);
    font-size: 13px;
    outline: none;
    transition: border-color 0.15s, box-shadow 0.15s;
  }}
  .filter:focus {{
    border-color: var(--accent);
    box-shadow: 0 0 0 3px var(--accent-glow);
  }}
  .btn-ghost {{
    height: 36px;
    padding: 0 14px;
    border-radius: 18px;
    border: 1px solid var(--border);
    background: var(--surface);
    color: var(--text);
    font-size: 12.5px;
    font-weight: 500;
    cursor: pointer;
    transition: background 0.14s, border-color 0.14s;
  }}
  .btn-ghost:hover {{ background: var(--surface-hover); border-color: var(--border-strong); }}
  .btn-accent {{
    height: 34px;
    padding: 0 14px;
    border-radius: 17px;
    border: none;
    background: var(--accent-solid);
    color: #ffffff;
    font-size: 12.5px;
    font-weight: 600;
    cursor: pointer;
    transition: filter 0.14s;
  }}
  .btn-accent:hover {{ filter: brightness(1.1); }}
  .folder-bar {{
    display: flex;
    align-items: center;
    gap: 8px;
    flex-wrap: wrap;
    margin-bottom: 16px;
    padding: 12px 14px;
    border-radius: 14px;
    background: var(--surface);
    border: 1px solid var(--border);
  }}
  .folder-chip {{
    display: inline-flex;
    align-items: center;
    gap: 6px;
    padding: 5px 11px;
    border-radius: 16px;
    background: var(--input-bg);
    border: 1px solid var(--border);
    font-size: 12.5px;
    font-weight: 500;
  }}
  .folder-dot {{
    width: 8px;
    height: 8px;
    border-radius: 50%;
    background: #fbbf24;
  }}
  .chip-cnt {{
    font-size: 11px;
    color: var(--muted);
  }}
  .chip-del {{
    border: none;
    background: transparent;
    color: var(--muted);
    cursor: pointer;
    font-size: 15px;
    line-height: 1;
    padding-left: 2px;
  }}
  .chip-del:hover {{ color: var(--danger); }}
  .list {{
    background: var(--surface);
    backdrop-filter: blur(12px);
    border: 1px solid var(--border);
    border-radius: 16px;
    overflow: hidden;
    box-shadow: 0 8px 28px rgba(0, 0, 0, 0.14);
  }}
  .row {{
    display: flex;
    align-items: center;
    border-bottom: 1px solid var(--border);
    transition: background 0.13s;
  }}
  .row:last-child {{ border-bottom: none; }}
  .row:hover {{ background: var(--surface-hover); }}
  .item {{
    flex: 1;
    min-width: 0;
    display: flex;
    align-items: center;
    gap: 14px;
    padding: 13px 18px;
    text-decoration: none;
    color: var(--text);
  }}
  .fav-box {{
    width: 32px;
    height: 32px;
    border-radius: 9px;
    background: var(--input-bg);
    border: 1px solid var(--border);
    display: flex;
    align-items: center;
    justify-content: center;
    flex-shrink: 0;
  }}
  .fav {{ width: 16px; height: 16px; border-radius: 3px; }}
  .meta {{ min-width: 0; flex: 1; }}
  .item-title {{ font-size: 14px; font-weight: 500; margin-bottom: 2px; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }}
  .item-url {{ font-size: 12px; color: var(--muted); overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }}
  .folder-sel {{
    height: 32px;
    padding: 0 10px;
    border-radius: 10px;
    border: 1px solid var(--border);
    background: var(--input-bg);
    color: var(--text);
    font-size: 12px;
    margin-right: 8px;
    outline: none;
  }}
  .del-btn {{
    background: transparent;
    border: 1px solid var(--border);
    border-radius: 14px;
    color: var(--danger);
    font-size: 12px;
    font-weight: 500;
    padding: 6px 13px;
    margin-right: 16px;
    cursor: pointer;
    transition: background 0.13s, border-color 0.13s;
  }}
  .del-btn:hover {{ background: rgba(239, 68, 68, 0.14); border-color: rgba(239, 68, 68, 0.35); }}
  .sync-card {{
    background: var(--surface);
    backdrop-filter: blur(12px);
    border: 1px solid var(--border-strong);
    border-radius: 16px;
    padding: 16px 18px;
    margin-bottom: 16px;
    box-shadow: 0 6px 22px rgba(0, 0, 0, 0.12);
  }}
  .sync-head {{
    display: flex;
    align-items: center;
    justify-content: space-between;
    flex-wrap: wrap;
    gap: 10px;
    margin-bottom: 12px;
  }}
  .sync-title {{
    font-size: 14px;
    font-weight: 600;
    display: flex;
    align-items: center;
    gap: 8px;
  }}
  .sync-title svg {{ color: var(--accent); }}
  .sync-grid {{
    display: flex;
    gap: 10px;
    flex-wrap: wrap;
    align-items: center;
  }}
  .sync-input {{
    flex: 1;
    min-width: 220px;
    height: 36px;
    padding: 0 14px;
    border-radius: 18px;
    border: 1px solid var(--border);
    background: var(--input-bg);
    color: var(--text);
    font-size: 12.5px;
    outline: none;
  }}
  .sync-input:focus {{
    border-color: var(--accent);
    box-shadow: 0 0 0 3px var(--accent-glow);
  }}
  .sync-actions {{
    display: flex;
    align-items: center;
    justify-content: space-between;
    flex-wrap: wrap;
    gap: 10px;
    margin-top: 12px;
  }}
  .sync-check {{
    display: inline-flex;
    align-items: center;
    gap: 7px;
    font-size: 12.5px;
    color: var(--muted);
    cursor: pointer;
  }}
  .sync-btns {{ display: flex; gap: 8px; flex-wrap: wrap; }}
  .sync-status {{
    margin-top: 10px;
    padding: 9px 13px;
    border-radius: 10px;
    font-size: 12.5px;
    font-weight: 500;
  }}
  .sync-status.ok {{
    background: rgba(22, 163, 74, 0.14);
    border: 1px solid rgba(22, 163, 74, 0.35);
    color: var(--ok);
  }}
  .sync-status.error {{
    background: rgba(239, 68, 68, 0.14);
    border: 1px solid rgba(239, 68, 68, 0.35);
    color: var(--danger);
  }}
  .empty {{ padding: 48px; text-align: center; color: var(--muted); font-size: 14px; }}
</style>
</head>
<body>
  <div class="container">
    <div class="header">
      <div class="title-wrap">
        <h1>Trình quản lý dấu trang</h1>
        <span class="count-pill">{total} trang</span>
      </div>
      <div style="display:flex;gap:8px;align-items:center;flex-wrap:wrap;">
        <input id="filter" class="filter" type="text" placeholder="Tìm dấu trang..." />
        <button class="btn-ghost" onclick="if(window.ipc) window.ipc.postMessage(JSON.stringify({{type:'import_bookmarks_html'}}))">Nhập HTML Chrome</button>
        <button class="btn-ghost" onclick="if(window.ipc) window.ipc.postMessage(JSON.stringify({{type:'export_bookmarks_html'}}))">Xuất HTML</button>
      </div>
    </div>
    <div class="sync-card">
      <div class="sync-head">
        <div class="sync-title">
          <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M17.5 19H9a7 7 0 1 1 6.71-9h1.79a4.5 4.5 0 1 1 0 9Z"/></svg>
          <span>Đồng bộ Cloud (Vercel)</span>
        </div>
        <label class="sync-check">
          <input id="syncAuto" type="checkbox" {auto_sync_checked} />
          <span>Tự động đồng bộ giữa các máy</span>
        </label>
      </div>
      <div class="sync-grid">
        <input id="syncUrl" class="sync-input" type="text" value="{sync_url_val}" placeholder="Sync URL (vd: https://ten-app.vercel.app/api/sync)" />
        <input id="syncSecret" class="sync-input" style="max-width:260px;" type="password" value="{sync_secret_val}" placeholder="Mã bí mật (SYNC_SECRET)" />
      </div>
      <div class="sync-actions">
        <div class="sync-btns">
          <button class="btn-accent" type="button" onclick="saveAndSync()">Lưu &amp; Đồng bộ ngay</button>
          <button class="btn-ghost" type="button" onclick="saveOnly()">Lưu cấu hình</button>
          <button class="btn-ghost" type="button" onclick="forcePush()">Đẩy lên Cloud</button>
          <button class="btn-ghost" type="button" onclick="forcePull()">Tải từ Cloud</button>
        </div>
      </div>
      {sync_banner}
    </div>
    <div class="folder-bar">
      <form id="newFolderForm" style="display:flex;gap:6px;align-items:center;">
        <input id="newFolderName" class="filter" style="width:190px;height:34px;" type="text" placeholder="Tên thư mục mới..." />
        <button class="btn-accent" type="submit">+ Tạo thư mục</button>
      </form>
      {folder_chips}
    </div>
    <div class="list">{rows}</div>
  </div>
  <script>
    function post(obj) {{ if (window.ipc) window.ipc.postMessage(JSON.stringify(obj)); }}
    function readSyncForm() {{
      return {{
        url: document.getElementById('syncUrl').value.trim(),
        secret: document.getElementById('syncSecret').value.trim(),
        auto_sync: document.getElementById('syncAuto').checked
      }};
    }}
    function saveOnly() {{
      var cfg = readSyncForm();
      post({{ type: 'save_sync_config', url: cfg.url, secret: cfg.secret, auto_sync: cfg.auto_sync }});
    }}
    function saveAndSync() {{
      saveOnly();
      post({{ type: 'sync_now' }});
    }}
    function forcePush() {{
      saveOnly();
      post({{ type: 'sync_force_push' }});
    }}
    function forcePull() {{
      saveOnly();
      post({{ type: 'sync_force_pull' }});
    }}
    function removeBm(url) {{ post({{ type: 'remove_bookmark', url: url }}); }}
    function moveBm(url, folder) {{ post({{ type: 'move_bookmark_to_folder', url: url, folder: folder || null }}); }}
    function delFolder(name) {{ post({{ type: 'delete_folder', name: name }}); }}
    document.getElementById('newFolderForm').addEventListener('submit', function(e) {{
      e.preventDefault();
      var name = document.getElementById('newFolderName').value.trim();
      if (!name) return;
      post({{ type: 'create_folder', name: name, move_url: null }});
    }});
    document.getElementById('filter').addEventListener('input', function(e) {{
      var q = e.target.value.toLowerCase();
      document.querySelectorAll('.row').forEach(function(el) {{
        el.style.display = (el.getAttribute('data-search') || '').toLowerCase().includes(q) ? 'flex' : 'none';
      }});
    }});
  </script>
</body>
</html>"##
    )
}

pub fn extensions_html(
    extensions: &[ExtensionInfo],
    status_msg: Option<&str>,
    is_error: bool,
    dark_mode: bool,
) -> String {
    let vars = theme_vars(dark_mode);
    let total = extensions.len();

    let banner = match status_msg {
        Some(msg) if !msg.is_empty() => {
            let escaped = escape_html(msg);
            let cls = if is_error { "banner error" } else { "banner ok" };
            format!(r#"<div class="{cls}">{escaped}</div>"#)
        }
        _ => String::new(),
    };

    let cards: String = if extensions.is_empty() {
        r#"<div class="empty">Chưa có tiện ích mở rộng nào được cài đặt.<br/>Dán link Chrome Web Store ở trên hoặc nhấn <b>Tải tiện ích đã giải nén</b>.</div>"#.to_string()
    } else {
        extensions
            .iter()
            .map(|ext| {
                let name = escape_html(&ext.name);
                let id = escape_html(&ext.id);
                let id_js = serde_json::to_string(&ext.id).unwrap_or_else(|_| "\"\"".into());
                let checked = if ext.enabled { "checked" } else { "" };
                let state_cls = if ext.enabled { "state-pill on" } else { "state-pill" };
                let state_text = if ext.enabled { "Đang bật" } else { "Đã tắt" };
                format!(
                    r#"<div class="card">
                        <div class="card-top">
                            <div class="ext-icon">
                              <svg width="20" height="20" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.9"><path d="M19.439 7.85c-.049.322.059.648.289.878l1.568 1.568c.47.47.706 1.087.706 1.704s-.235 1.233-.706 1.704l-1.611 1.611a.98.98 0 0 1-.837.276c-.47-.07-.802-.48-.968-.925a2.501 2.501 0 1 0-3.214 3.214c.446.166.855.497.925.968a.979.979 0 0 1-.276.837l-1.61 1.61a2.404 2.404 0 0 1-1.705.707 2.402 2.402 0 0 1-1.704-.706l-1.568-1.568a1.026 1.026 0 0 0-.877-.29c-.493.074-.84.504-1.02.968a2.5 2.5 0 1 1-3.237-3.237c.464-.18.894-.527.967-1.02a1.026 1.026 0 0 0-.289-.877l-1.568-1.568A2.402 2.402 0 0 1 1.998 12c0-.617.236-1.234.706-1.704L4.315 8.685a.98.98 0 0 1 .837-.276c.47.07.802.48.968.925a2.501 2.501 0 1 0 3.214-3.214c-.446-.166-.855-.497-.925-.968a.979.979 0 0 1 .276-.837l1.61-1.61a2.404 2.404 0 0 1 1.705-.707 2.402 2.402 0 0 1 1.704.706l1.568 1.568c.23.23.556.338.877.29.493-.074.84-.504 1.02-.968a2.5 2.5 0 1 1 3.237 3.237c-.464.18-.894.527-.967 1.02Z"/></svg>
                            </div>
                            <div class="ext-meta">
                                <div class="ext-name">{name}</div>
                                <div class="ext-id">ID: {id}</div>
                            </div>
                        </div>
                        <div class="card-actions">
                            <button class="btn-outline" onclick='removeExt({id_js})'>Xóa</button>
                            <label class="switch-wrap">
                                <span class="{state_cls}">{state_text}</span>
                                <input class="toggle" type="checkbox" {checked} onchange='toggleExt({id_js}, this.checked)' />
                            </label>
                        </div>
                    </div>"#
                )
            })
            .collect()
    };

    format!(
        r##"<!DOCTYPE html>
<html lang="vi">
<head>
<meta charset="UTF-8" />
<title>Tiện ích mở rộng</title>
<style>
  :root {{{vars}}}
  * {{ box-sizing: border-box; margin: 0; padding: 0; }}
  body {{
    font-family: 'Segoe UI Variable Text', 'Segoe UI', system-ui, sans-serif;
    background-color: var(--bg);
    background-image: var(--bg-ambient);
    background-attachment: fixed;
    color: var(--text);
    padding: 32px 24px;
    min-height: 100vh;
    -webkit-font-smoothing: antialiased;
  }}
  .container {{ max-width: 960px; margin: 0 auto; }}
  .header {{
    display: flex;
    align-items: center;
    justify-content: space-between;
    flex-wrap: wrap;
    gap: 14px;
    margin-bottom: 22px;
  }}
  .title-wrap {{ display: flex; align-items: center; gap: 10px; }}
  h1 {{ font-size: 24px; font-weight: 700; letter-spacing: -0.4px; }}
  .count-pill {{
    padding: 3px 10px;
    border-radius: 999px;
    background: var(--surface);
    border: 1px solid var(--border);
    color: var(--muted);
    font-size: 12px;
    font-weight: 600;
  }}
  .install-box {{
    background: var(--surface);
    backdrop-filter: blur(12px);
    border: 1px solid var(--border-strong);
    border-radius: 16px;
    padding: 20px 22px;
    margin-bottom: 20px;
    box-shadow: 0 8px 28px rgba(0, 0, 0, 0.14);
  }}
  .install-title {{ font-size: 14.5px; font-weight: 600; margin-bottom: 12px; }}
  .install-row {{ display: flex; gap: 10px; flex-wrap: wrap; }}
  .install-input {{
    flex: 1;
    min-width: 260px;
    height: 42px;
    padding: 0 16px;
    border-radius: 21px;
    border: 1px solid var(--border);
    background: var(--input-bg);
    color: var(--text);
    font-size: 13.5px;
    outline: none;
    transition: border-color 0.15s, box-shadow 0.15s;
  }}
  .install-input:focus {{
    border-color: var(--accent);
    box-shadow: 0 0 0 3px var(--accent-glow);
  }}
  .btn-primary {{
    height: 42px;
    padding: 0 22px;
    border: none;
    border-radius: 21px;
    background: var(--accent-solid);
    color: #fff;
    font-size: 13.5px;
    font-weight: 600;
    cursor: pointer;
    box-shadow: 0 4px 14px var(--accent-glow);
    transition: filter 0.14s, transform 0.1s;
  }}
  .btn-primary:hover {{ filter: brightness(1.1); }}
  .btn-primary:active {{ transform: scale(0.97); }}
  .btn-secondary {{
    height: 38px;
    padding: 0 16px;
    border: 1px solid var(--border);
    border-radius: 19px;
    background: var(--surface);
    color: var(--text);
    font-size: 13px;
    font-weight: 500;
    cursor: pointer;
    transition: background 0.14s, border-color 0.14s;
  }}
  .btn-secondary:hover {{ background: var(--surface-hover); border-color: var(--border-strong); }}
  .hint {{ margin-top: 12px; font-size: 12.5px; color: var(--muted); line-height: 1.55; }}
  .banner {{
    padding: 13px 16px;
    border-radius: 14px;
    margin-bottom: 18px;
    font-size: 13.5px;
    font-weight: 500;
  }}
  .banner.ok {{
    background: rgba(22, 163, 74, 0.14);
    border: 1px solid rgba(22, 163, 74, 0.35);
    color: var(--ok);
  }}
  .banner.error {{
    background: rgba(239, 68, 68, 0.14);
    border: 1px solid rgba(239, 68, 68, 0.35);
    color: var(--danger);
  }}
  .grid {{
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(295px, 1fr));
    gap: 16px;
  }}
  .card {{
    background: var(--surface);
    backdrop-filter: blur(12px);
    border: 1px solid var(--border);
    border-radius: 16px;
    padding: 18px;
    display: flex;
    flex-direction: column;
    justify-content: space-between;
    gap: 16px;
    transition: border-color 0.15s, transform 0.15s, box-shadow 0.15s;
  }}
  .card:hover {{
    border-color: var(--border-strong);
    transform: translateY(-2px);
    box-shadow: 0 10px 26px rgba(0, 0, 0, 0.16);
  }}
  .card-top {{ display: flex; gap: 13px; align-items: flex-start; }}
  .ext-icon {{
    width: 44px;
    height: 44px;
    border-radius: 12px;
    background: rgba(124, 179, 255, 0.12);
    border: 1px solid var(--border);
    color: var(--accent);
    display: flex;
    align-items: center;
    justify-content: center;
    flex-shrink: 0;
  }}
  .ext-meta {{ min-width: 0; flex: 1; }}
  .ext-name {{ font-size: 15px; font-weight: 600; margin-bottom: 4px; word-break: break-word; }}
  .ext-id {{ font-size: 11.5px; color: var(--muted); word-break: break-all; font-family: ui-monospace, Consolas, monospace; }}
  .card-actions {{
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding-top: 13px;
    border-top: 1px solid var(--border);
  }}
  .btn-outline {{
    padding: 6px 14px;
    border-radius: 14px;
    border: 1px solid var(--border);
    background: transparent;
    color: var(--danger);
    font-size: 12.5px;
    font-weight: 500;
    cursor: pointer;
    transition: background 0.13s, border-color 0.13s;
  }}
  .btn-outline:hover {{ background: rgba(239, 68, 68, 0.14); border-color: rgba(239, 68, 68, 0.35); }}
  .switch-wrap {{
    display: flex;
    align-items: center;
    gap: 8px;
    cursor: pointer;
  }}
  .state-pill {{
    font-size: 11.5px;
    font-weight: 600;
    color: var(--muted);
  }}
  .state-pill.on {{ color: var(--ok); }}
  .toggle {{
    appearance: none;
    width: 38px;
    height: 22px;
    border-radius: 11px;
    background: var(--border-strong);
    position: relative;
    cursor: pointer;
    transition: background 0.18s;
  }}
  .toggle::after {{
    content: "";
    position: absolute;
    top: 3px;
    left: 3px;
    width: 16px;
    height: 16px;
    border-radius: 50%;
    background: #ffffff;
    box-shadow: 0 1px 3px rgba(0,0,0,0.3);
    transition: transform 0.18s;
  }}
  .toggle:checked {{ background: var(--accent-solid); }}
  .toggle:checked::after {{ transform: translateX(16px); }}
  .empty {{
    grid-column: 1 / -1;
    background: var(--surface);
    border: 1px solid var(--border);
    border-radius: 16px;
    padding: 48px;
    text-align: center;
    color: var(--muted);
    line-height: 1.75;
    font-size: 14px;
  }}
</style>
</head>
<body>
  <div class="container">
    <div class="header">
      <div class="title-wrap">
        <h1>Tiện ích mở rộng</h1>
        <span class="count-pill">{total} đã cài</span>
      </div>
      <button class="btn-secondary" onclick="loadUnpacked()">Tải tiện ích đã giải nén (Load Unpacked)</button>
    </div>

    {banner}

    <div class="install-box">
      <div class="install-title">Cài đặt từ Chrome Web Store (Link hoặc ID 32 ký tự)</div>
      <form class="install-row" id="installForm">
        <input id="extInput" class="install-input" type="text" placeholder="Dán link chromewebstore.google.com hoặc ID 32 ký tự..." />
        <button class="btn-primary" type="submit">Cài đặt</button>
      </form>
      <div class="hint">
        Mẹo: Khi mở bất kỳ trang tiện ích nào trên <b>Chrome Web Store</b>, nút màu xanh <b>"Cài Extension"</b> sẽ tự động xuất hiện ngay bên phải thanh địa chỉ để cài chỉ với 1 lần nhấn.
      </div>
    </div>

    <div class="grid">
      {cards}
    </div>
  </div>
  <script>
    function post(obj) {{
      if (window.ipc) window.ipc.postMessage(JSON.stringify(obj));
    }}
    document.getElementById('installForm').addEventListener('submit', function(e) {{
      e.preventDefault();
      var val = document.getElementById('extInput').value.trim();
      if (!val) return;
      post({{ type: 'install_extension_from_url', input: val }});
    }});
    function loadUnpacked() {{
      post({{ type: 'install_unpacked_extension' }});
    }}
    function toggleExt(id, enabled) {{
      post({{ type: 'toggle_extension', id: id, enabled: enabled }});
    }}
    function removeExt(id) {{
      post({{ type: 'remove_extension', id: id }});
    }}
  </script>
</body>
</html>"##
    )
}
