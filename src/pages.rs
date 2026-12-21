use crate::extensions::ExtensionInfo;
use crate::storage::{Bookmark, GoogleAuthData, HistoryEntry};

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

    let (bg, bg_grad, text, card_bg, card_hover, input_bg, border, muted, pill_bg) = if dark_mode {
        (
            "#1e1f22",
            "radial-gradient(circle at 50% 0%, #263147 0%, #1e1f22 60%)",
            "#e3e3e3",
            "#2b2d31",
            "rgba(255,255,255,0.08)",
            "#2b2d31",
            "#3c3f45",
            "#9aa0a6",
            "#2b2d31",
        )
    } else {
        (
            "#ffffff",
            "radial-gradient(circle at 50% 0%, #edf4ff 0%, #ffffff 58%)",
            "#1f1f1f",
            "#edf2fa",
            "rgba(11,87,208,0.07)",
            "#ffffff",
            "#dfe3eb",
            "#5f6368",
            "#f1f5fb",
        )
    };

    format!(
        r##"<!DOCTYPE html>
<html lang="vi">
<head>
<meta charset="UTF-8" />
<meta name="viewport" content="width=device-width, initial-scale=1.0" />
<title>Tab mới</title>
<style>
  * {{ box-sizing: border-box; margin: 0; padding: 0; }}
  body {{
    font-family: 'Segoe UI Variable Text', 'Segoe UI', system-ui, -apple-system, sans-serif;
    background: {bg};
    background-image: {bg_grad};
    color: {text};
    min-height: 100vh;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    padding: 32px 20px;
  }}
  .top-links {{
    position: fixed;
    top: 16px;
    right: 22px;
    display: flex;
    gap: 8px;
  }}
  .top-pill {{
    height: 32px;
    padding: 0 13px;
    border-radius: 16px;
    border: 1px solid {border};
    background: {pill_bg};
    color: {text};
    font-size: 12.5px;
    cursor: pointer;
    display: flex;
    align-items: center;
    gap: 6px;
    transition: background 0.14s, transform 0.1s;
  }}
  .top-pill:hover {{ background: {card_hover}; }}

  .logo {{
    font-size: 62px;
    font-weight: 700;
    letter-spacing: -2px;
    margin-bottom: 30px;
    user-select: none;
  }}
  .c1 {{ color: #4285F4; }}
  .c2 {{ color: #EA4335; }}
  .c3 {{ color: #FBBC05; }}
  .c4 {{ color: #34A853; }}

  .search-form {{
    width: 100%;
    max-width: 600px;
    position: relative;
    margin-bottom: 38px;
  }}
  .search-input {{
    width: 100%;
    height: 50px;
    padding: 0 22px 0 52px;
    border-radius: 25px;
    border: 1px solid {border};
    background: {input_bg};
    color: {text};
    font-size: 15.5px;
    outline: none;
    box-shadow: 0 2px 12px rgba(0, 0, 0, 0.08);
    transition: box-shadow 0.16s ease, border-color 0.16s ease;
  }}
  .search-input:focus {{
    box-shadow: 0 4px 18px rgba(11, 87, 208, 0.22);
    border-color: #4285F4;
  }}
  .search-icon {{
    position: absolute;
    left: 19px;
    top: 50%;
    transform: translateY(-50%);
    color: {muted};
    pointer-events: none;
  }}

  .shortcuts {{
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(100px, 112px));
    gap: 10px;
    justify-content: center;
    width: 100%;
    max-width: 620px;
  }}
  .shortcut {{
    display: flex;
    flex-direction: column;
    align-items: center;
    padding: 14px 8px;
    border-radius: 14px;
    text-decoration: none;
    color: {text};
    transition: background 0.15s ease, transform 0.15s ease;
  }}
  .shortcut:hover {{
    background: {card_hover};
    transform: translateY(-2px);
  }}
  .shortcut-icon {{
    width: 50px;
    height: 50px;
    border-radius: 50%;
    background: {card_bg};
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
  }}
  .shortcut-icon .fallback {{
    font-size: 20px;
    font-weight: 600;
    color: #4285F4;
    align-items: center;
    justify-content: center;
  }}
  .shortcut-label {{
    font-size: 13px;
    max-width: 96px;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }}
  .footer-hint {{
    margin-top: 46px;
    font-size: 12px;
    color: {muted};
    text-align: center;
  }}
</style>
</head>
<body>
  <div class="top-links">
    <button class="top-pill" onclick="openPage('rustchrome://sync')">Đồng bộ Google</button>
    <button class="top-pill" onclick="openPage('rustchrome://extensions')">Tiện ích</button>
    <button class="top-pill" onclick="openPage('rustchrome://bookmarks')">Dấu trang</button>
    <button class="top-pill" onclick="openPage('rustchrome://history')">Lịch sử</button>
  </div>

  <div class="logo">
    <span class="c1">R</span><span class="c2">u</span><span class="c3">s</span><span class="c1">t</span><span class="c4">C</span><span class="c2">h</span><span class="c3">r</span><span class="c1">o</span><span class="c4">m</span><span class="c2">e</span>
  </div>
  <form class="search-form" id="searchForm">
    <svg class="search-icon" width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.1" stroke-linecap="round" stroke-linejoin="round">
      <circle cx="11" cy="11" r="8"></circle>
      <line x1="21" y1="21" x2="16.65" y2="16.65"></line>
    </svg>
    <input id="q" class="search-input" type="text" placeholder="Tìm kiếm trên Google hoặc nhập địa chỉ web" autofocus autocomplete="off" />
  </form>
  <div class="shortcuts">
    {shortcuts_html}
  </div>
  <div class="footer-hint">Ctrl+T: Tab mới &bull; Ctrl+W: Đóng tab &bull; Ctrl+L: Thanh địa chỉ &bull; Ctrl+D: Dấu trang &bull; F12: DevTools</div>
  <script>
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

pub fn history_html(history: &[HistoryEntry], dark_mode: bool) -> String {
    let (bg, text, card_bg, border, muted, input_bg) = if dark_mode {
        ("#1e1f22", "#e3e3e3", "#2b2d31", "#3c3f45", "#9aa0a6", "#23252a")
    } else {
        ("#f4f6fa", "#1f1f1f", "#ffffff", "#e0e3eb", "#5f6368", "#ffffff")
    };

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
                        <img class="fav" src="{fav}" alt="" onerror="this.style.visibility='hidden'" />
                        <div class="meta">
                          <div class="item-title">{title}</div>
                          <div class="item-url">{url}</div>
                        </div>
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
  * {{ box-sizing: border-box; margin: 0; padding: 0; }}
  body {{
    font-family: 'Segoe UI Variable Text', 'Segoe UI', system-ui, sans-serif;
    background: {bg};
    color: {text};
    padding: 28px;
  }}
  .container {{ max-width: 860px; margin: 0 auto; }}
  .header {{
    display: flex;
    align-items: center;
    justify-content: space-between;
    flex-wrap: wrap;
    gap: 12px;
    margin-bottom: 18px;
  }}
  h1 {{ font-size: 22px; font-weight: 600; }}
  .controls {{ display: flex; gap: 10px; align-items: center; }}
  .filter {{
    height: 36px;
    width: 260px;
    padding: 0 14px;
    border-radius: 18px;
    border: 1px solid {border};
    background: {input_bg};
    color: {text};
    font-size: 13px;
    outline: none;
  }}
  .filter:focus {{ border-color: #0b57d0; }}
  .btn {{
    height: 36px;
    background: #d93025;
    color: #fff;
    border: none;
    border-radius: 18px;
    padding: 0 16px;
    font-size: 13px;
    font-weight: 500;
    cursor: pointer;
  }}
  .btn:hover {{ opacity: 0.92; }}
  .list {{
    background: {card_bg};
    border: 1px solid {border};
    border-radius: 14px;
    overflow: hidden;
  }}
  .item {{
    display: flex;
    align-items: center;
    gap: 12px;
    padding: 12px 18px;
    border-bottom: 1px solid {border};
    text-decoration: none;
    color: {text};
    transition: background 0.12s;
  }}
  .item:last-child {{ border-bottom: none; }}
  .item:hover {{ background: rgba(66,133,244,0.08); }}
  .fav {{ width: 16px; height: 16px; border-radius: 3px; flex-shrink: 0; }}
  .meta {{ min-width: 0; flex: 1; }}
  .item-title {{ font-size: 14px; font-weight: 500; margin-bottom: 2px; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }}
  .item-url {{ font-size: 12px; color: {muted}; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }}
  .empty {{ padding: 40px; text-align: center; color: {muted}; }}
</style>
</head>
<body>
  <div class="container">
    <div class="header">
      <h1>Lịch sử duyệt web</h1>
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

pub fn bookmarks_html(bookmarks: &[Bookmark], dark_mode: bool) -> String {
    let (bg, text, card_bg, border, muted, input_bg) = if dark_mode {
        ("#1e1f22", "#e3e3e3", "#2b2d31", "#3c3f45", "#9aa0a6", "#23252a")
    } else {
        ("#f4f6fa", "#1f1f1f", "#ffffff", "#e0e3eb", "#5f6368", "#ffffff")
    };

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
                format!(
                    r#"<div class="row" data-search="{title} {url}">
                        <a class="item" href="{url}">
                            <img class="fav" src="{fav}" alt="" onerror="this.style.visibility='hidden'" />
                            <div class="meta">
                              <div class="item-title">{title}</div>
                              <div class="item-url">{url}</div>
                            </div>
                        </a>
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
  * {{ box-sizing: border-box; margin: 0; padding: 0; }}
  body {{
    font-family: 'Segoe UI Variable Text', 'Segoe UI', system-ui, sans-serif;
    background: {bg};
    color: {text};
    padding: 28px;
  }}
  .container {{ max-width: 860px; margin: 0 auto; }}
  .header {{
    display: flex;
    align-items: center;
    justify-content: space-between;
    flex-wrap: wrap;
    gap: 12px;
    margin-bottom: 18px;
  }}
  h1 {{ font-size: 22px; font-weight: 600; }}
  .filter {{
    height: 36px;
    width: 260px;
    padding: 0 14px;
    border-radius: 18px;
    border: 1px solid {border};
    background: {input_bg};
    color: {text};
    font-size: 13px;
    outline: none;
  }}
  .filter:focus {{ border-color: #0b57d0; }}
  .list {{
    background: {card_bg};
    border: 1px solid {border};
    border-radius: 14px;
    overflow: hidden;
  }}
  .row {{
    display: flex;
    align-items: center;
    border-bottom: 1px solid {border};
  }}
  .row:last-child {{ border-bottom: none; }}
  .item {{
    flex: 1;
    min-width: 0;
    display: flex;
    align-items: center;
    gap: 12px;
    padding: 12px 18px;
    text-decoration: none;
    color: {text};
  }}
  .item:hover {{ background: rgba(66,133,244,0.08); }}
  .fav {{ width: 16px; height: 16px; border-radius: 3px; flex-shrink: 0; }}
  .meta {{ min-width: 0; flex: 1; }}
  .item-title {{ font-size: 14px; font-weight: 500; margin-bottom: 2px; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }}
  .item-url {{ font-size: 12px; color: {muted}; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }}
  .del-btn {{
    background: transparent;
    border: 1px solid {border};
    border-radius: 14px;
    color: #d93025;
    font-size: 12px;
    padding: 5px 12px;
    margin-right: 14px;
    cursor: pointer;
  }}
  .del-btn:hover {{ background: rgba(217,48,37,0.1); }}
  .empty {{ padding: 40px; text-align: center; color: {muted}; }}
</style>
</head>
<body>
  <div class="container">
    <div class="header">
      <h1>Trình quản lý dấu trang</h1>
      <div style="display:flex;gap:8px;align-items:center;flex-wrap:wrap;">
        <input id="filter" class="filter" type="text" placeholder="Tìm dấu trang..." />
        <button class="del-btn" style="color:inherit;margin-right:0;" onclick="if(window.ipc) window.ipc.postMessage(JSON.stringify({{type:'import_bookmarks_html'}}))">Nhập HTML Chrome</button>
        <button class="del-btn" style="color:inherit;margin-right:0;" onclick="if(window.ipc) window.ipc.postMessage(JSON.stringify({{type:'export_bookmarks_html'}}))">Xuất HTML</button>
      </div>
    </div>
    <div class="list">{rows}</div>
  </div>
  <script>
    function removeBm(url) {{
      if (window.ipc) window.ipc.postMessage(JSON.stringify({{ type: 'remove_bookmark', url: url }}));
    }}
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
    let (bg, text, card_bg, border, muted, input_bg, ok_text, err_text) = if dark_mode {
        (
            "#1e1f22", "#e3e3e3", "#2b2d31", "#3c3f45", "#9aa0a6", "#23252a", "#81c995", "#f28b82",
        )
    } else {
        (
            "#f4f6fa", "#1f1f1f", "#ffffff", "#e0e3eb", "#5f6368", "#ffffff", "#146c2e", "#c5221f",
        )
    };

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
                                <span class="state-lbl">{state_text}</span>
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
  * {{ box-sizing: border-box; margin: 0; padding: 0; }}
  body {{
    font-family: 'Segoe UI Variable Text', 'Segoe UI', system-ui, sans-serif;
    background: {bg};
    color: {text};
    padding: 28px;
  }}
  .container {{ max-width: 940px; margin: 0 auto; }}
  .header {{
    display: flex;
    align-items: center;
    justify-content: space-between;
    flex-wrap: wrap;
    gap: 12px;
    margin-bottom: 18px;
  }}
  h1 {{ font-size: 22px; font-weight: 600; }}
  .install-box {{
    background: {card_bg};
    border: 1px solid {border};
    border-radius: 14px;
    padding: 18px 20px;
    margin-bottom: 18px;
  }}
  .install-title {{ font-size: 14px; font-weight: 600; margin-bottom: 10px; }}
  .install-row {{ display: flex; gap: 10px; flex-wrap: wrap; }}
  .install-input {{
    flex: 1;
    min-width: 260px;
    height: 40px;
    padding: 0 16px;
    border-radius: 20px;
    border: 1px solid {border};
    background: {input_bg};
    color: {text};
    font-size: 13.5px;
    outline: none;
  }}
  .install-input:focus {{ border-color: #0b57d0; }}
  .btn-primary {{
    height: 40px;
    padding: 0 18px;
    border: none;
    border-radius: 20px;
    background: #0b57d0;
    color: #fff;
    font-size: 13px;
    font-weight: 500;
    cursor: pointer;
  }}
  .btn-primary:hover {{ opacity: 0.92; }}
  .btn-secondary {{
    height: 36px;
    padding: 0 16px;
    border: 1px solid {border};
    border-radius: 18px;
    background: {card_bg};
    color: {text};
    font-size: 13px;
    cursor: pointer;
  }}
  .btn-secondary:hover {{ background: rgba(11,87,208,0.08); }}
  .hint {{ margin-top: 10px; font-size: 12px; color: {muted}; line-height: 1.5; }}
  .banner {{
    padding: 12px 16px;
    border-radius: 12px;
    margin-bottom: 16px;
    font-size: 13.5px;
  }}
  .banner.ok {{
    background: rgba(20, 108, 46, 0.14);
    border: 1px solid rgba(20, 108, 46, 0.35);
    color: {ok_text};
  }}
  .banner.error {{
    background: rgba(217, 48, 37, 0.14);
    border: 1px solid rgba(217, 48, 37, 0.35);
    color: {err_text};
  }}
  .grid {{
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(290px, 1fr));
    gap: 14px;
  }}
  .card {{
    background: {card_bg};
    border: 1px solid {border};
    border-radius: 14px;
    padding: 18px;
    display: flex;
    flex-direction: column;
    justify-content: space-between;
    gap: 14px;
  }}
  .card-top {{ display: flex; gap: 12px; align-items: flex-start; }}
  .ext-icon {{
    width: 42px;
    height: 42px;
    border-radius: 12px;
    background: rgba(11,87,208,0.12);
    color: #4285F4;
    display: flex;
    align-items: center;
    justify-content: center;
    flex-shrink: 0;
  }}
  .ext-meta {{ min-width: 0; flex: 1; }}
  .ext-name {{ font-size: 15px; font-weight: 600; margin-bottom: 4px; word-break: break-word; }}
  .ext-id {{ font-size: 11.5px; color: {muted}; word-break: break-all; }}
  .card-actions {{
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding-top: 12px;
    border-top: 1px solid {border};
  }}
  .btn-outline {{
    padding: 6px 14px;
    border-radius: 14px;
    border: 1px solid {border};
    background: transparent;
    color: {err_text};
    font-size: 12.5px;
    cursor: pointer;
  }}
  .btn-outline:hover {{ background: rgba(217,48,37,0.1); }}
  .switch-wrap {{
    display: flex;
    align-items: center;
    gap: 8px;
    cursor: pointer;
    font-size: 12.5px;
    color: {muted};
  }}
  .toggle {{
    appearance: none;
    width: 36px;
    height: 20px;
    border-radius: 10px;
    background: {border};
    position: relative;
    cursor: pointer;
    transition: background 0.16s;
  }}
  .toggle::after {{
    content: "";
    position: absolute;
    top: 2px;
    left: 2px;
    width: 16px;
    height: 16px;
    border-radius: 50%;
    background: #ffffff;
    transition: transform 0.16s;
  }}
  .toggle:checked {{ background: #0b57d0; }}
  .toggle:checked::after {{ transform: translateX(16px); }}
  .empty {{
    grid-column: 1 / -1;
    background: {card_bg};
    border: 1px solid {border};
    border-radius: 14px;
    padding: 40px;
    text-align: center;
    color: {muted};
    line-height: 1.7;
  }}
</style>
</head>
<body>
  <div class="container">
    <div class="header">
      <h1>Tiện ích mở rộng</h1>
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

pub fn sync_html(
    google: &GoogleAuthData,
    bookmark_count: usize,
    syncing: bool,
    status_msg: Option<&str>,
    is_error: bool,
    dark_mode: bool,
) -> String {
    let (bg, text, card_bg, border, muted, input_bg, ok_text, err_text) = if dark_mode {
        (
            "#1e1f22", "#e3e3e3", "#2b2d31", "#3c3f45", "#9aa0a6", "#23252a", "#81c995", "#f28b82",
        )
    } else {
        (
            "#f4f6fa", "#1f1f1f", "#ffffff", "#e0e3eb", "#5f6368", "#ffffff", "#146c2e", "#c5221f",
        )
    };

    let banner = match status_msg {
        Some(msg) if !msg.is_empty() => {
            let escaped = escape_html(msg);
            let cls = if is_error { "banner error" } else { "banner ok" };
            format!(r#"<div class="{cls}">{escaped}</div>"#)
        }
        _ => String::new(),
    };

    let client_id = escape_html(&google.client_id);
    let client_secret = escape_html(&google.client_secret);

    let account_card = if google.is_signed_in() {
        let name = escape_html(if google.user_name.is_empty() {
            "Tài khoản Google"
        } else {
            &google.user_name
        });
        let email = escape_html(&google.user_email);
        let pic = escape_html(&google.user_picture);
        let avatar = if !pic.is_empty() {
            format!(r#"<img class="avatar" src="{pic}" alt="" />"#)
        } else {
            r#"<div class="avatar fallback">G</div>"#.to_string()
        };
        let sync_btn_label = if syncing {
            "Đang đồng bộ..."
        } else {
            "Đồng bộ ngay"
        };
        let disabled = if syncing { "disabled" } else { "" };

        format!(
            r#"<div class="card profile-card">
                <div class="profile-left">
                    {avatar}
                    <div>
                        <div class="profile-name">{name}</div>
                        <div class="profile-email">{email}</div>
                        <div class="profile-meta">Đang lưu {bookmark_count} dấu trang &bull; Tự động đồng bộ lên Google Drive (appDataFolder)</div>
                    </div>
                </div>
                <div class="profile-actions">
                    <button class="btn-primary" {disabled} onclick="post({{type:'google_sync_now'}})">{sync_btn_label}</button>
                    <button class="btn-danger" onclick="post({{type:'google_sign_out'}})">Đăng xuất</button>
                </div>
            </div>"#
        )
    } else {
        let disabled = if syncing { "disabled" } else { "" };
        let label = if syncing {
            "Đang chờ đăng nhập trên trình duyệt..."
        } else {
            "Đăng nhập bằng Google"
        };
        format!(
            r##"<div class="card signin-card">
                <div>
                    <div class="card-title">Đồng bộ dấu trang với tài khoản Google</div>
                    <div class="card-desc">Đăng nhập Google để tự động lưu và đồng bộ {bookmark_count} dấu trang của bạn lên thư mục riêng tư trên Google Drive, dùng chung giữa nhiều máy tính.</div>
                </div>
                <button class="btn-google" {disabled} onclick="post({{type:'google_sign_in'}})">
                    <svg width="18" height="18" viewBox="0 0 24 24">
                        <path fill="#4285F4" d="M23.49 12.27c0-.79-.07-1.54-.2-2.27H12v4.51h6.47c-.29 1.48-1.14 2.73-2.4 3.58v3h3.86c2.26-2.09 3.56-5.17 3.56-8.82z"/>
                        <path fill="#34A853" d="M12 24c3.24 0 5.95-1.08 7.93-2.91l-3.86-3c-1.08.72-2.45 1.16-4.07 1.16-3.13 0-5.78-2.11-6.73-4.96H1.29v3.09C3.26 21.3 7.31 24 12 24z"/>
                        <path fill="#FBBC05" d="M5.27 14.29c-.25-.72-.38-1.49-.38-2.29s.14-1.57.38-2.29V6.62H1.29A11.99 11.99 0 0 0 0 12c0 1.92.46 3.74 1.29 5.38l3.98-3.09z"/>
                        <path fill="#EA4335" d="M12 4.75c1.77 0 3.35.61 4.6 1.8l3.42-3.42C17.95 1.19 15.24 0 12 0 7.31 0 3.26 2.7 1.29 6.62l3.98 3.09c.95-2.85 3.6-4.96 6.73-4.96z"/>
                    </svg>
                    <span>{label}</span>
                </button>
            </div>"##
        )
    };

    format!(
        r##"<!DOCTYPE html>
<html lang="vi">
<head>
<meta charset="UTF-8" />
<title>Tài khoản &amp; Đồng bộ Google</title>
<style>
  * {{ box-sizing: border-box; margin: 0; padding: 0; }}
  body {{
    font-family: 'Segoe UI Variable Text', 'Segoe UI', system-ui, sans-serif;
    background: {bg};
    color: {text};
    padding: 28px;
  }}
  .container {{ max-width: 860px; margin: 0 auto; }}
  h1 {{ font-size: 22px; font-weight: 600; margin-bottom: 18px; }}
  .banner {{
    padding: 12px 16px;
    border-radius: 12px;
    margin-bottom: 16px;
    font-size: 13.5px;
  }}
  .banner.ok {{
    background: rgba(20, 108, 46, 0.14);
    border: 1px solid rgba(20, 108, 46, 0.35);
    color: {ok_text};
  }}
  .banner.error {{
    background: rgba(217, 48, 37, 0.14);
    border: 1px solid rgba(217, 48, 37, 0.35);
    color: {err_text};
  }}
  .card {{
    background: {card_bg};
    border: 1px solid {border};
    border-radius: 14px;
    padding: 20px;
    margin-bottom: 16px;
  }}
  .profile-card, .signin-card {{
    display: flex;
    align-items: center;
    justify-content: space-between;
    flex-wrap: wrap;
    gap: 16px;
  }}
  .profile-left {{ display: flex; align-items: center; gap: 14px; }}
  .avatar {{
    width: 52px;
    height: 52px;
    border-radius: 50%;
    object-fit: cover;
    border: 2px solid #4285F4;
  }}
  .avatar.fallback {{
    background: #4285F4;
    color: #fff;
    display: flex;
    align-items: center;
    justify-content: center;
    font-size: 22px;
    font-weight: 700;
  }}
  .profile-name {{ font-size: 16px; font-weight: 600; }}
  .profile-email {{ font-size: 13px; color: {muted}; margin-top: 2px; }}
  .profile-meta {{ font-size: 12px; color: {ok_text}; margin-top: 4px; }}
  .profile-actions {{ display: flex; gap: 10px; flex-wrap: wrap; }}
  .card-title {{ font-size: 15px; font-weight: 600; margin-bottom: 6px; }}
  .card-desc {{ font-size: 13px; color: {muted}; line-height: 1.55; max-width: 520px; }}
  .btn-google {{
    height: 42px;
    padding: 0 20px;
    border-radius: 21px;
    border: 1px solid {border};
    background: #ffffff;
    color: #1f1f1f;
    font-size: 13.5px;
    font-weight: 600;
    cursor: pointer;
    display: flex;
    align-items: center;
    gap: 10px;
    box-shadow: 0 1px 4px rgba(0,0,0,0.12);
  }}
  .btn-google:hover {{ background: #f8f9fa; }}
  .btn-google:disabled, .btn-primary:disabled {{ opacity: 0.65; cursor: wait; }}
  .btn-primary {{
    height: 38px;
    padding: 0 18px;
    border-radius: 19px;
    border: none;
    background: #0b57d0;
    color: #fff;
    font-size: 13px;
    font-weight: 500;
    cursor: pointer;
  }}
  .btn-primary:hover {{ opacity: 0.92; }}
  .btn-secondary {{
    height: 38px;
    padding: 0 16px;
    border-radius: 19px;
    border: 1px solid {border};
    background: transparent;
    color: {text};
    font-size: 13px;
    cursor: pointer;
  }}
  .btn-secondary:hover {{ background: rgba(66,133,244,0.08); }}
  .btn-danger {{
    height: 38px;
    padding: 0 16px;
    border-radius: 19px;
    border: 1px solid {border};
    background: transparent;
    color: {err_text};
    font-size: 13px;
    cursor: pointer;
  }}
  .btn-danger:hover {{ background: rgba(217,48,37,0.1); }}
  .field-row {{ display: flex; flex-direction: column; gap: 6px; margin-top: 12px; }}
  .field-row label {{ font-size: 12.5px; color: {muted}; }}
  .field-input {{
    height: 38px;
    padding: 0 14px;
    border-radius: 10px;
    border: 1px solid {border};
    background: {input_bg};
    color: {text};
    font-size: 13px;
    outline: none;
  }}
  .field-input:focus {{ border-color: #0b57d0; }}
  .guide {{
    margin-top: 14px;
    padding-top: 12px;
    border-top: 1px solid {border};
    font-size: 12.5px;
    color: {muted};
    line-height: 1.7;
  }}
  .guide ol {{ padding-left: 18px; margin-top: 4px; }}
  .btn-row {{ display: flex; gap: 10px; flex-wrap: wrap; margin-top: 14px; }}
</style>
</head>
<body>
  <div class="container">
    <h1>Tài khoản &amp; Đồng bộ Google</h1>

    {banner}
    {account_card}

    <div class="card">
      <div class="card-title">Chuyển dấu trang từ Google Chrome (HTML)</div>
      <div class="card-desc">Bạn có thể nhập toàn bộ dấu trang đã xuất từ Google Chrome (Chrome &rarr; Dấu trang &rarr; Trình quản lý dấu trang &rarr; Xuất dấu trang) vào RustChrome chỉ với 1 lần nhấn.</div>
      <div class="btn-row">
        <button class="btn-primary" onclick="post({{type:'import_bookmarks_html'}})">Nhập dấu trang từ Chrome (.html)</button>
        <button class="btn-secondary" onclick="post({{type:'export_bookmarks_html'}})">Xuất dấu trang ra file (.html)</button>
      </div>
    </div>

    <div class="card">
      <div class="card-title">Cấu hình Google OAuth Client (Desktop App)</div>
      <form id="oauthForm">
        <div class="field-row">
          <label>Google OAuth Client ID</label>
          <input id="clientId" class="field-input" type="text" value="{client_id}" placeholder="xxxxxxxxxxxx-xxxxxxxxxxxxxxxx.apps.googleusercontent.com" />
        </div>
        <div class="field-row">
          <label>Google OAuth Client Secret (nếu Google cấp kèm)</label>
          <input id="clientSecret" class="field-input" type="password" value="{client_secret}" placeholder="GOCSPX-..." />
        </div>
        <div class="btn-row">
          <button class="btn-primary" type="submit">Lưu cấu hình OAuth</button>
        </div>
      </form>
      <div class="guide">
        <b>Cách lấy Client ID miễn phí trong 2 phút:</b>
        <ol>
          <li>Vào <b>console.cloud.google.com</b> &rarr; Tạo Project mới (ví dụ: RustChrome).</li>
          <li>Vào <b>APIs &amp; Services &rarr; Library</b> &rarr; Tìm và bật <b>Google Drive API</b>.</li>
          <li>Vào <b>OAuth consent screen</b> &rarr; Chọn <b>External</b> &rarr; Thêm email của bạn vào mục <b>Test users</b>.</li>
          <li>Vào <b>Credentials &rarr; Create Credentials &rarr; OAuth client ID</b> &rarr; Chọn <b>Desktop app</b> &rarr; Copy <b>Client ID</b> và <b>Client Secret</b> dán vào ô trên rồi nhấn Lưu.</li>
        </ol>
      </div>
    </div>
  </div>
  <script>
    function post(obj) {{
      if (window.ipc) window.ipc.postMessage(JSON.stringify(obj));
    }}
    document.getElementById('oauthForm').addEventListener('submit', function(e) {{
      e.preventDefault();
      post({{
        type: 'save_google_oauth',
        client_id: document.getElementById('clientId').value.trim(),
        client_secret: document.getElementById('clientSecret').value.trim()
      }});
    }});
  </script>
</body>
</html>"##
    )
}
