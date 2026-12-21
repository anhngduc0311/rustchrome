use crate::storage::{Bookmark, HistoryEntry};

fn escape_html(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#39;")
}

pub fn new_tab_html(bookmarks: &[Bookmark], dark_mode: bool) -> String {
    let shortcuts_html: String = bookmarks
        .iter()
        .take(8)
        .map(|b| {
            let title = escape_html(&b.title);
            let url = escape_html(&b.url);
            let initial = b
                .title
                .chars()
                .next()
                .unwrap_or('W')
                .to_uppercase()
                .to_string();
            format!(
                r#"<a class="shortcut" href="{url}" title="{title}">
                    <div class="shortcut-icon">{initial}</div>
                    <div class="shortcut-label">{title}</div>
                </a>"#
            )
        })
        .collect();

    let (bg, text, card_bg, card_hover, input_bg, border, muted) = if dark_mode {
        (
            "#202124", "#e8eaed", "#292a2d", "#35363a", "#303134", "#3c4043", "#9aa0a6",
        )
    } else {
        (
            "#ffffff", "#202124", "#f1f3f4", "#e8eaed", "#ffffff", "#dfe1e5", "#5f6368",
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
    font-family: 'Segoe UI', system-ui, -apple-system, sans-serif;
    background: {bg};
    color: {text};
    min-height: 100vh;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    padding: 32px 16px;
  }}
  .logo {{
    font-size: 56px;
    font-weight: 700;
    letter-spacing: -1.5px;
    margin-bottom: 28px;
    user-select: none;
  }}
  .c1 {{ color: #4285F4; }}
  .c2 {{ color: #EA4335; }}
  .c3 {{ color: #FBBC05; }}
  .c4 {{ color: #34A853; }}
  .search-form {{
    width: 100%;
    max-width: 584px;
    position: relative;
    margin-bottom: 36px;
  }}
  .search-input {{
    width: 100%;
    height: 48px;
    padding: 0 22px 0 48px;
    border-radius: 24px;
    border: 1px solid {border};
    background: {input_bg};
    color: {text};
    font-size: 16px;
    outline: none;
    box-shadow: 0 1px 6px rgba(32,33,36,0.14);
    transition: box-shadow 0.15s ease;
  }}
  .search-input:focus {{
    box-shadow: 0 2px 10px rgba(66,133,244,0.28);
    border-color: #4285F4;
  }}
  .search-icon {{
    position: absolute;
    left: 17px;
    top: 50%;
    transform: translateY(-50%);
    color: {muted};
    pointer-events: none;
  }}
  .shortcuts {{
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(96px, 112px));
    gap: 12px;
    justify-content: center;
    width: 100%;
    max-width: 560px;
  }}
  .shortcut {{
    display: flex;
    flex-direction: column;
    align-items: center;
    padding: 14px 8px;
    border-radius: 12px;
    text-decoration: none;
    color: {text};
    transition: background 0.15s ease;
  }}
  .shortcut:hover {{
    background: {card_hover};
  }}
  .shortcut-icon {{
    width: 48px;
    height: 48px;
    border-radius: 50%;
    background: {card_bg};
    display: flex;
    align-items: center;
    justify-content: center;
    font-size: 20px;
    font-weight: 600;
    color: #4285F4;
    margin-bottom: 10px;
  }}
  .shortcut-label {{
    font-size: 13px;
    max-width: 96px;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }}
  .footer-hint {{
    margin-top: 44px;
    font-size: 12px;
    color: {muted};
  }}
</style>
</head>
<body>
  <div class="logo">
    <span class="c1">R</span><span class="c2">u</span><span class="c3">s</span><span class="c1">t</span><span class="c4">C</span><span class="c2">h</span><span class="c3">r</span><span class="c1">o</span><span class="c4">m</span><span class="c2">e</span>
  </div>
  <form class="search-form" id="searchForm">
    <svg class="search-icon" width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
      <circle cx="11" cy="11" r="8"></circle>
      <line x1="21" y1="21" x2="16.65" y2="16.65"></line>
    </svg>
    <input id="q" class="search-input" type="text" placeholder="Tìm kiếm trên Google hoặc nhập URL" autofocus autocomplete="off" />
  </form>
  <div class="shortcuts">
    {shortcuts_html}
  </div>
  <div class="footer-hint">Phím tắt: Ctrl+T (Tab mới) • Ctrl+W (Đóng tab) • Ctrl+L (Thanh địa chỉ) • Ctrl+R (Tải lại) • F12 (DevTools)</div>
  <script>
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
    let (bg, text, card_bg, border, muted) = if dark_mode {
        ("#202124", "#e8eaed", "#292a2d", "#3c4043", "#9aa0a6")
    } else {
        ("#f8f9fa", "#202124", "#ffffff", "#dadce0", "#5f6368")
    };

    let rows: String = if history.is_empty() {
        format!(r#"<div class="empty">Chưa có lịch sử duyệt web nào.</div>"#)
    } else {
        history
            .iter()
            .map(|h| {
                let title = escape_html(&h.title);
                let url = escape_html(&h.url);
                format!(
                    r#"<a class="item" href="{url}">
                        <div class="item-title">{title}</div>
                        <div class="item-url">{url}</div>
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
    font-family: 'Segoe UI', system-ui, sans-serif;
    background: {bg};
    color: {text};
    padding: 28px;
  }}
  .container {{
    max-width: 820px;
    margin: 0 auto;
  }}
  .header {{
    display: flex;
    align-items: center;
    justify-content: space-between;
    margin-bottom: 20px;
  }}
  h1 {{ font-size: 22px; font-weight: 600; }}
  .btn {{
    background: #ea4335;
    color: #fff;
    border: none;
    border-radius: 8px;
    padding: 8px 14px;
    font-size: 13px;
    cursor: pointer;
  }}
  .btn:hover {{ opacity: 0.9; }}
  .list {{
    background: {card_bg};
    border: 1px solid {border};
    border-radius: 12px;
    overflow: hidden;
  }}
  .item {{
    display: block;
    padding: 12px 18px;
    border-bottom: 1px solid {border};
    text-decoration: none;
    color: {text};
  }}
  .item:last-child {{ border-bottom: none; }}
  .item:hover {{ background: rgba(66,133,244,0.08); }}
  .item-title {{ font-size: 14px; font-weight: 500; margin-bottom: 3px; }}
  .item-url {{ font-size: 12px; color: {muted}; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }}
  .empty {{ padding: 36px; text-align: center; color: {muted}; }}
</style>
</head>
<body>
  <div class="container">
    <div class="header">
      <h1>Lịch sử duyệt web</h1>
      <button class="btn" onclick="if(window.ipc) window.ipc.postMessage(JSON.stringify({{type:'clear_history'}}))">Xóa lịch sử</button>
    </div>
    <div class="list">{rows}</div>
  </div>
</body>
</html>"##
    )
}

pub fn bookmarks_html(bookmarks: &[Bookmark], dark_mode: bool) -> String {
    let (bg, text, card_bg, border, muted) = if dark_mode {
        ("#202124", "#e8eaed", "#292a2d", "#3c4043", "#9aa0a6")
    } else {
        ("#f8f9fa", "#202124", "#ffffff", "#dadce0", "#5f6368")
    };

    let rows: String = if bookmarks.is_empty() {
        r#"<div class="empty">Chưa có dấu trang nào. Nhấn biểu tượng ngôi sao ★ trên thanh địa chỉ để lưu trang.</div>"#.to_string()
    } else {
        bookmarks
            .iter()
            .map(|b| {
                let title = escape_html(&b.title);
                let url = escape_html(&b.url);
                let url_js = serde_json::to_string(&b.url).unwrap_or_else(|_| "\"\"".into());
                format!(
                    r#"<div class="row">
                        <a class="item" href="{url}">
                            <div class="item-title">{title}</div>
                            <div class="item-url">{url}</div>
                        </a>
                        <button class="del-btn" onclick='removeBm({url_js})' title="Xóa dấu trang">✕</button>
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
    font-family: 'Segoe UI', system-ui, sans-serif;
    background: {bg};
    color: {text};
    padding: 28px;
  }}
  .container {{ max-width: 820px; margin: 0 auto; }}
  h1 {{ font-size: 22px; font-weight: 600; margin-bottom: 20px; }}
  .list {{
    background: {card_bg};
    border: 1px solid {border};
    border-radius: 12px;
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
    padding: 12px 18px;
    text-decoration: none;
    color: {text};
  }}
  .item:hover {{ background: rgba(66,133,244,0.08); }}
  .item-title {{ font-size: 14px; font-weight: 500; margin-bottom: 3px; }}
  .item-url {{ font-size: 12px; color: {muted}; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }}
  .del-btn {{
    background: transparent;
    border: none;
    color: {muted};
    font-size: 14px;
    padding: 12px 16px;
    cursor: pointer;
  }}
  .del-btn:hover {{ color: #ea4335; }}
  .empty {{ padding: 36px; text-align: center; color: {muted}; }}
</style>
</head>
<body>
  <div class="container">
    <h1>Trình quản lý dấu trang</h1>
    <div class="list">{rows}</div>
  </div>
  <script>
    function removeBm(url) {{
      if (window.ipc) {{
        window.ipc.postMessage(JSON.stringify({{ type: 'remove_bookmark', url: url }}));
      }}
    }}
  </script>
</body>
</html>"##
    )
}
