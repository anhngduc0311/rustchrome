use crate::storage::Bookmark;

pub fn folder_popup_html(folder: &str, items: &[&Bookmark], dark_mode: bool) -> String {
    let payload = serde_json::json!({
        "folder": folder,
        "dark_mode": dark_mode,
        "items": items,
    });
    let payload_json = serde_json::to_string(&payload)
        .unwrap_or_else(|_| "{}".to_string())
        .replace("</", "<\\/");

    format!(
        r##"<!DOCTYPE html>
<html lang="vi">
<head>
<meta charset="UTF-8" />
<style>
  :root {{
    --card-bg: #101520;
    --card-border: rgba(168, 206, 255, 0.24);
    --header-bg: rgba(255, 255, 255, 0.035);
    --divider: rgba(168, 206, 255, 0.12);
    --text: #eef4ff;
    --muted: #8f9db6;
    --hover-bg: rgba(124, 179, 255, 0.12);
    --icon-box: rgba(255, 255, 255, 0.06);
    --accent: #7cb3ff;
    --danger: #f87171;
    --danger-hover: rgba(239, 68, 68, 0.16);
  }}
  body.light {{
    --card-bg: #ffffff;
    --card-border: rgba(15, 65, 160, 0.2);
    --header-bg: #f5f8fd;
    --divider: rgba(15, 65, 160, 0.12);
    --text: #141b29;
    --muted: #5a6880;
    --hover-bg: rgba(26, 104, 235, 0.08);
    --icon-box: #eef4fc;
    --accent: #1a68eb;
    --danger: #dc2626;
    --danger-hover: rgba(220, 38, 38, 0.1);
  }}

  * {{ box-sizing: border-box; margin: 0; padding: 0; user-select: none; }}
  html, body {{
    width: 100%;
    height: 100%;
    overflow: hidden;
    background: var(--card-bg);
    font-family: 'Segoe UI Variable Text', 'Segoe UI', system-ui, -apple-system, sans-serif;
    color: var(--text);
    -webkit-font-smoothing: antialiased;
  }}

  .card {{
    width: 100%;
    height: 100%;
    display: flex;
    flex-direction: column;
    background: var(--card-bg);
    border: 1px solid var(--card-border);
    overflow: hidden;
  }}

  .header {{
    height: 40px;
    padding: 0 13px;
    display: flex;
    align-items: center;
    gap: 8px;
    background: var(--header-bg);
    border-bottom: 1px solid var(--divider);
    flex-shrink: 0;
  }}
  .folder-icon {{
    width: 16px;
    height: 16px;
    flex-shrink: 0;
    color: #fbbf24;
  }}
  .folder-title {{
    flex: 1;
    font-size: 13px;
    font-weight: 600;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }}
  .count-badge {{
    font-size: 11px;
    font-weight: 600;
    color: var(--muted);
    background: var(--icon-box);
    border: 1px solid var(--divider);
    border-radius: 999px;
    padding: 2px 8px;
    flex-shrink: 0;
  }}

  .list {{
    flex: 1;
    min-height: 0;
    overflow-y: auto;
    padding: 6px;
  }}
  .list::-webkit-scrollbar {{ width: 5px; }}
  .list::-webkit-scrollbar-track {{ background: transparent; }}
  .list::-webkit-scrollbar-thumb {{ background: var(--divider); border-radius: 3px; }}

  .empty {{
    height: 100%;
    min-height: 84px;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    text-align: center;
    padding: 12px 16px;
    gap: 5px;
    color: var(--muted);
  }}
  .empty-icon {{
    width: 28px;
    height: 28px;
    border-radius: 8px;
    background: var(--icon-box);
    border: 1px solid var(--divider);
    display: flex;
    align-items: center;
    justify-content: center;
    color: var(--muted);
    margin-bottom: 2px;
  }}
  .empty-title {{ font-size: 12.5px; font-weight: 600; color: var(--text); opacity: 0.85; }}
  .empty-sub {{ font-size: 11.5px; color: var(--muted); line-height: 1.4; }}

  .bm-row {{
    height: 42px;
    padding: 0 6px 0 8px;
    border-radius: 9px;
    display: flex;
    align-items: center;
    gap: 10px;
    cursor: grab;
    transition: background 0.12s ease, opacity 0.12s ease;
  }}
  .bm-row:hover {{ background: var(--hover-bg); }}
  .bm-row.dragging {{ opacity: 0.45; cursor: grabbing; }}

  .fav-box {{
    width: 26px;
    height: 26px;
    border-radius: 7px;
    background: var(--icon-box);
    border: 1px solid var(--divider);
    display: flex;
    align-items: center;
    justify-content: center;
    flex-shrink: 0;
    color: var(--muted);
  }}
  .fav-box img {{ width: 15px; height: 15px; border-radius: 3px; object-fit: contain; }}

  .bm-meta {{ flex: 1; min-width: 0; }}
  .bm-title {{
    font-size: 12.5px;
    font-weight: 500;
    color: var(--text);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }}
  .bm-host {{
    font-size: 11px;
    color: var(--muted);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }}

  .row-actions {{
    display: flex;
    align-items: center;
    gap: 2px;
    opacity: 0;
    transition: opacity 0.12s;
    flex-shrink: 0;
  }}
  .bm-row:hover .row-actions {{ opacity: 1; }}
  .row-btn {{
    width: 24px;
    height: 24px;
    border-radius: 6px;
    border: none;
    background: transparent;
    color: var(--muted);
    display: flex;
    align-items: center;
    justify-content: center;
    cursor: pointer;
    transition: background 0.12s, color 0.12s;
  }}
  .row-btn:hover {{ background: var(--icon-box); color: var(--text); }}
  .row-btn.del:hover {{ background: var(--danger-hover); color: var(--danger); }}

  .footer {{
    padding: 6px;
    border-top: 1px solid var(--divider);
    display: flex;
    flex-direction: column;
    gap: 2px;
    flex-shrink: 0;
  }}
  .action-btn {{
    height: 32px;
    width: 100%;
    padding: 0 10px;
    border: none;
    border-radius: 8px;
    background: transparent;
    color: var(--text);
    font-size: 12.5px;
    font-weight: 500;
    display: flex;
    align-items: center;
    gap: 9px;
    cursor: pointer;
    text-align: left;
    transition: background 0.12s, color 0.12s;
  }}
  .action-btn span {{
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }}
  .action-btn svg {{ flex-shrink: 0; color: var(--accent); }}
  .action-btn:hover {{ background: var(--hover-bg); }}
  .action-btn.danger {{ color: var(--danger); }}
  .action-btn.danger svg {{ color: var(--danger); }}
  .action-btn.danger:hover {{ background: var(--danger-hover); }}
</style>
</head>
<body>
  <div class="card">
    <div class="header">
      <svg class="folder-icon" viewBox="0 0 24 24" fill="currentColor">
        <path d="M10 4H4c-1.1 0-2 .9-2 2v12c0 1.1.9 2 2 2h16c1.1 0 2-.9 2-2V8c0-1.1-.9-2-2-2h-8l-2-2z"/>
      </svg>
      <div class="folder-title" id="folderTitle"></div>
      <span class="count-badge" id="countBadge">0</span>
    </div>
    <div class="list" id="list"></div>
    <div class="footer">
      <button class="action-btn" id="btnAddCurrent">
        <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.2" stroke-linecap="round"><line x1="12" y1="5" x2="12" y2="19"/><line x1="5" y1="12" x2="19" y2="12"/></svg>
        <span id="addLabel"></span>
      </button>
      <button class="action-btn danger" id="btnDeleteFolder">
        <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><polyline points="3 6 5 6 21 6"/><path d="M19 6l-1 14a2 2 0 0 1-2 2H8a2 2 0 0 1-2-2L5 6"/><path d="M10 11v6"/><path d="M14 11v6"/><path d="M9 6V4a1 1 0 0 1 1-1h4a1 1 0 0 1 1 1v2"/></svg>
        <span id="delLabel"></span>
      </button>
    </div>
  </div>

  <script>
    const INITIAL_DATA = {payload_json};
    const GLOBE = '<svg width="13" height="13" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8"><circle cx="12" cy="12" r="9"/><path d="M3 12h18"/><path d="M12 3a14 14 0 0 1 0 18"/><path d="M12 3a14 14 0 0 0 0 18"/></svg>';
    const MOVE_OUT = '<svg width="13" height="13" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M12 19V5"/><path d="m5 12 7-7 7 7"/></svg>';
    const NEW_TAB = '<svg width="13" height="13" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M18 13v6a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V8a2 2 0 0 1 2-2h6"/><polyline points="15 3 21 3 21 9"/><line x1="10" y1="14" x2="21" y2="3"/></svg>';
    const CLOSE = '<svg width="13" height="13" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.2" stroke-linecap="round"><line x1="18" y1="6" x2="6" y2="18"/><line x1="6" y1="6" x2="18" y2="18"/></svg>';

    let currentFolder = '';

    function send(payload) {{
      if (window.ipc) window.ipc.postMessage(JSON.stringify(payload));
    }}

    function hostOf(rawUrl) {{
      try {{
        return new URL(rawUrl).hostname.replace(/^www\./, '');
      }} catch (_) {{ return rawUrl; }}
    }}

    function favOf(rawUrl) {{
      try {{
        const u = new URL(rawUrl);
        if (u.protocol === 'http:' || u.protocol === 'https:') {{
          return 'https://www.google.com/s2/favicons?domain=' + encodeURIComponent(u.hostname) + '&sz=32';
        }}
      }} catch (_) {{}}
      return null;
    }}

    window.addEventListener('contextmenu', (e) => e.preventDefault());
    window.addEventListener('keydown', (e) => {{
      if (e.key === 'Escape') send({{ type: 'close_folder_popup' }});
    }});

    document.getElementById('btnAddCurrent').onclick = () => {{
      if (currentFolder) send({{ type: 'folder_add_current', folder: currentFolder }});
    }};
    document.getElementById('btnDeleteFolder').onclick = () => {{
      if (currentFolder) send({{ type: 'delete_folder', name: currentFolder }});
    }};

    window.__renderFolder = function(data) {{
      currentFolder = data.folder || '';
      document.body.classList.toggle('light', !data.dark_mode);

      document.getElementById('folderTitle').textContent = currentFolder;
      const items = data.items || [];
      document.getElementById('countBadge').textContent = items.length + ' trang';
      document.getElementById('addLabel').textContent = 'Thêm trang hiện tại vào "' + currentFolder + '"';
      document.getElementById('delLabel').textContent = 'Xóa thư mục "' + currentFolder + '"';

      const list = document.getElementById('list');
      list.innerHTML = '';

      if (items.length === 0) {{
        list.innerHTML =
          '<div class="empty">' +
            '<div class="empty-icon">' +
              '<svg width="15" height="15" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.9"><path d="M22 19a2 2 0 0 1-2 2H4a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2h5l2 3h9a2 2 0 0 1 2 2z"/></svg>' +
            '</div>' +
            '<div class="empty-title">Thư mục trống</div>' +
            '<div class="empty-sub">Kéo dấu trang thả vào đây hoặc nhấn thêm trang hiện tại</div>' +
          '</div>';
        return;
      }}

      for (const bm of items) {{
        const row = document.createElement('div');
        row.className = 'bm-row';
        row.draggable = true;
        row.title = bm.title + '\n' + bm.url + '\n(Kéo thả lên thanh dấu trang để đưa ra ngoài)';
        row.ondragstart = (e) => {{
          row.classList.add('dragging');
          e.dataTransfer.effectAllowed = 'move';
          e.dataTransfer.setData('text/plain', 'rustchrome-bm:' + bm.url);
        }};
        row.ondragend = () => {{
          row.classList.remove('dragging');
        }};
        row.onclick = () => send({{ type: 'folder_open_url', url: bm.url, new_tab: false }});
        row.onauxclick = (e) => {{
          if (e.button === 1) {{
            e.preventDefault();
            send({{ type: 'folder_open_url', url: bm.url, new_tab: true }});
          }}
        }};

        const favBox = document.createElement('div');
        favBox.className = 'fav-box';
        const fav = favOf(bm.url);
        if (fav) {{
          const img = document.createElement('img');
          img.src = fav;
          img.onerror = () => {{ favBox.innerHTML = GLOBE; }};
          favBox.appendChild(img);
        }} else {{
          favBox.innerHTML = GLOBE;
        }}

        const meta = document.createElement('div');
        meta.className = 'bm-meta';
        const t = document.createElement('div');
        t.className = 'bm-title';
        t.textContent = bm.title || bm.url;
        const h = document.createElement('div');
        h.className = 'bm-host';
        h.textContent = hostOf(bm.url);
        meta.appendChild(t);
        meta.appendChild(h);

        const actions = document.createElement('div');
        actions.className = 'row-actions';

        const btnOut = document.createElement('button');
        btnOut.className = 'row-btn';
        btnOut.title = 'Đưa ra thanh dấu trang';
        btnOut.innerHTML = MOVE_OUT;
        btnOut.onclick = (e) => {{
          e.stopPropagation();
          send({{ type: 'move_bookmark_to_folder', url: bm.url, folder: null }});
        }};

        const btnNew = document.createElement('button');
        btnNew.className = 'row-btn';
        btnNew.title = 'Mở trong tab mới';
        btnNew.innerHTML = NEW_TAB;
        btnNew.onclick = (e) => {{
          e.stopPropagation();
          send({{ type: 'folder_open_url', url: bm.url, new_tab: true }});
        }};

        const btnDel = document.createElement('button');
        btnDel.className = 'row-btn del';
        btnDel.title = 'Xóa dấu trang';
        btnDel.innerHTML = CLOSE;
        btnDel.onclick = (e) => {{
          e.stopPropagation();
          send({{ type: 'remove_bookmark', url: bm.url }});
        }};

        actions.appendChild(btnOut);
        actions.appendChild(btnNew);
        actions.appendChild(btnDel);

        row.appendChild(favBox);
        row.appendChild(meta);
        row.appendChild(actions);
        list.appendChild(row);
      }}
    }};

    window.__renderFolder(INITIAL_DATA);
  </script>
</body>
</html>"##
    )
}

#[derive(serde::Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum OverflowItem {
    Folder { name: String, count: usize },
    Bookmark { title: String, url: String },
}

pub fn overflow_popup_html(items: &[OverflowItem], dark_mode: bool) -> String {
    let payload = serde_json::json!({
        "dark_mode": dark_mode,
        "items": items,
    });
    let payload_json = serde_json::to_string(&payload)
        .unwrap_or_else(|_| "{}".to_string())
        .replace("</", "<\\/");

    format!(
        r##"<!DOCTYPE html>
<html lang="vi">
<head>
<meta charset="UTF-8" />
<style>
  :root {{
    --card-bg: #101520;
    --card-border: rgba(168, 206, 255, 0.24);
    --divider: rgba(168, 206, 255, 0.12);
    --text: #eef4ff;
    --muted: #8f9db6;
    --hover-bg: rgba(124, 179, 255, 0.12);
    --icon-box: rgba(255, 255, 255, 0.06);
    --danger: #f87171;
    --danger-hover: rgba(239, 68, 68, 0.16);
  }}
  body.light {{
    --card-bg: #ffffff;
    --card-border: rgba(15, 65, 160, 0.2);
    --divider: rgba(15, 65, 160, 0.12);
    --text: #141b29;
    --muted: #5a6880;
    --hover-bg: rgba(26, 104, 235, 0.08);
    --icon-box: #eef4fc;
    --danger: #dc2626;
    --danger-hover: rgba(220, 38, 38, 0.1);
  }}
  * {{ box-sizing: border-box; margin: 0; padding: 0; user-select: none; }}
  html, body {{
    width: 100%;
    height: 100%;
    overflow: hidden;
    background: var(--card-bg);
    font-family: 'Segoe UI Variable Text', 'Segoe UI', system-ui, -apple-system, sans-serif;
    color: var(--text);
    -webkit-font-smoothing: antialiased;
  }}
  .card {{
    width: 100%;
    height: 100%;
    display: flex;
    flex-direction: column;
    background: var(--card-bg);
    border: 1px solid var(--card-border);
    overflow: hidden;
  }}
  .list {{
    flex: 1;
    min-height: 0;
    overflow-y: auto;
    padding: 6px;
  }}
  .list::-webkit-scrollbar {{ width: 5px; }}
  .list::-webkit-scrollbar-track {{ background: transparent; }}
  .list::-webkit-scrollbar-thumb {{ background: var(--divider); border-radius: 3px; }}

  .row {{
    height: 36px;
    padding: 0 6px 0 9px;
    border-radius: 8px;
    display: flex;
    align-items: center;
    gap: 10px;
    cursor: pointer;
    transition: background 0.12s ease;
  }}
  .row:hover {{ background: var(--hover-bg); }}

  .ico-box {{
    width: 22px;
    height: 22px;
    border-radius: 6px;
    background: var(--icon-box);
    display: flex;
    align-items: center;
    justify-content: center;
    flex-shrink: 0;
    color: var(--muted);
  }}
  .ico-box img {{ width: 15px; height: 15px; border-radius: 3px; object-fit: contain; }}
  .ico-box.folder {{ color: #fbbf24; background: transparent; }}

  .label {{
    flex: 1;
    min-width: 0;
    font-size: 13px;
    font-weight: 450;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }}
  .cnt {{
    font-size: 11px;
    color: var(--muted);
    padding: 1px 7px;
    border-radius: 999px;
    background: var(--icon-box);
    flex-shrink: 0;
  }}
  .row-actions {{
    display: flex;
    align-items: center;
    gap: 2px;
    opacity: 0;
    transition: opacity 0.12s;
    flex-shrink: 0;
  }}
  .row:hover .row-actions {{ opacity: 1; }}
  .row-btn {{
    width: 24px;
    height: 24px;
    border-radius: 6px;
    border: none;
    background: transparent;
    color: var(--muted);
    display: flex;
    align-items: center;
    justify-content: center;
    cursor: pointer;
  }}
  .row-btn:hover {{ background: var(--icon-box); color: var(--text); }}
  .row-btn.del:hover {{ background: var(--danger-hover); color: var(--danger); }}
</style>
</head>
<body>
  <div class="card">
    <div class="list" id="list"></div>
  </div>
  <script>
    const DATA = {payload_json};
    const GLOBE = '<svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8"><circle cx="12" cy="12" r="9"/><path d="M3 12h18"/><path d="M12 3a14 14 0 0 1 0 18"/><path d="M12 3a14 14 0 0 0 0 18"/></svg>';
    const FOLDER = '<svg width="15" height="15" viewBox="0 0 24 24" fill="currentColor"><path d="M10 4H4c-1.1 0-2 .9-2 2v12c0 1.1.9 2 2 2h16c1.1 0 2-.9 2-2V8c0-1.1-.9-2-2-2h-8l-2-2z"/></svg>';
    const NEW_TAB = '<svg width="13" height="13" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M18 13v6a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V8a2 2 0 0 1 2-2h6"/><polyline points="15 3 21 3 21 9"/><line x1="10" y1="14" x2="21" y2="3"/></svg>';
    const CLOSE = '<svg width="13" height="13" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.2" stroke-linecap="round"><line x1="18" y1="6" x2="6" y2="18"/><line x1="6" y1="6" x2="18" y2="18"/></svg>';

    function send(payload) {{
      if (window.ipc) window.ipc.postMessage(JSON.stringify(payload));
    }}
    function favOf(rawUrl) {{
      try {{
        const u = new URL(rawUrl);
        if (u.protocol === 'http:' || u.protocol === 'https:') {{
          return 'https://www.google.com/s2/favicons?domain=' + encodeURIComponent(u.hostname) + '&sz=32';
        }}
      }} catch (_) {{}}
      return null;
    }}

    window.addEventListener('contextmenu', (e) => e.preventDefault());
    window.addEventListener('keydown', (e) => {{
      if (e.key === 'Escape') send({{ type: 'close_folder_popup' }});
    }});

    document.body.classList.toggle('light', !DATA.dark_mode);
    const list = document.getElementById('list');

    for (const item of DATA.items || []) {{
      const row = document.createElement('div');
      row.className = 'row';

      if (item.kind === 'folder') {{
        row.title = 'Thư mục: ' + item.name;
        row.onclick = () => send({{ type: 'open_folder_menu', folder: item.name, x: null }});
        const ico = document.createElement('div');
        ico.className = 'ico-box folder';
        ico.innerHTML = FOLDER;
        const lbl = document.createElement('div');
        lbl.className = 'label';
        lbl.textContent = item.name;
        const cnt = document.createElement('span');
        cnt.className = 'cnt';
        cnt.textContent = item.count;
        row.appendChild(ico);
        row.appendChild(lbl);
        row.appendChild(cnt);
      }} else {{
        row.title = item.title + '\n' + item.url;
        row.onclick = () => send({{ type: 'folder_open_url', url: item.url, new_tab: false }});
        row.onauxclick = (e) => {{
          if (e.button === 1) {{
            e.preventDefault();
            send({{ type: 'folder_open_url', url: item.url, new_tab: true }});
          }}
        }};

        const ico = document.createElement('div');
        ico.className = 'ico-box';
        const fav = favOf(item.url);
        if (fav) {{
          const img = document.createElement('img');
          img.src = fav;
          img.onerror = () => {{ ico.innerHTML = GLOBE; }};
          ico.appendChild(img);
        }} else {{
          ico.innerHTML = GLOBE;
        }}

        const lbl = document.createElement('div');
        lbl.className = 'label';
        lbl.textContent = item.title || item.url;

        const actions = document.createElement('div');
        actions.className = 'row-actions';

        const btnNew = document.createElement('button');
        btnNew.className = 'row-btn';
        btnNew.title = 'Mở trong tab mới';
        btnNew.innerHTML = NEW_TAB;
        btnNew.onclick = (e) => {{
          e.stopPropagation();
          send({{ type: 'folder_open_url', url: item.url, new_tab: true }});
        }};

        const btnDel = document.createElement('button');
        btnDel.className = 'row-btn del';
        btnDel.title = 'Xóa dấu trang';
        btnDel.innerHTML = CLOSE;
        btnDel.onclick = (e) => {{
          e.stopPropagation();
          send({{ type: 'remove_bookmark', url: item.url }});
          send({{ type: 'close_folder_popup' }});
        }};

        actions.appendChild(btnNew);
        actions.appendChild(btnDel);

        row.appendChild(ico);
        row.appendChild(lbl);
        row.appendChild(actions);
      }}
      list.appendChild(row);
    }}
  </script>
</body>
</html>"##
    )
}

#[derive(serde::Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum ContextMenuKind {
    Bookmark { url: String, folders: Vec<String> },
    Folder { folder: String },
    Bar { folders: Vec<String> },
}

pub fn context_menu_popup_html(menu: &ContextMenuKind, dark_mode: bool) -> String {
    let payload = serde_json::json!({
        "dark_mode": dark_mode,
        "menu": menu,
    });
    let payload_json = serde_json::to_string(&payload)
        .unwrap_or_else(|_| "{}".to_string())
        .replace("</", "<\\/");

    format!(
        r##"<!DOCTYPE html>
<html lang="vi">
<head>
<meta charset="UTF-8" />
<style>
  :root {{
    --card-bg: #101520;
    --card-border: rgba(168, 206, 255, 0.24);
    --divider: rgba(168, 206, 255, 0.12);
    --text: #eef4ff;
    --muted: #8f9db6;
    --hover-bg: rgba(124, 179, 255, 0.12);
    --accent: #7cb3ff;
    --danger: #f87171;
    --danger-hover: rgba(239, 68, 68, 0.16);
  }}
  body.light {{
    --card-bg: #ffffff;
    --card-border: rgba(15, 65, 160, 0.2);
    --divider: rgba(15, 65, 160, 0.12);
    --text: #141b29;
    --muted: #5a6880;
    --hover-bg: rgba(26, 104, 235, 0.08);
    --accent: #1a68eb;
    --danger: #dc2626;
    --danger-hover: rgba(220, 38, 38, 0.1);
  }}
  * {{ box-sizing: border-box; margin: 0; padding: 0; user-select: none; }}
  html, body {{
    width: 100%;
    height: 100%;
    overflow: hidden;
    background: var(--card-bg);
    font-family: 'Segoe UI Variable Text', 'Segoe UI', system-ui, -apple-system, sans-serif;
    color: var(--text);
    -webkit-font-smoothing: antialiased;
  }}
  .card {{
    width: 100%;
    height: 100%;
    display: flex;
    flex-direction: column;
    background: var(--card-bg);
    border: 1px solid var(--card-border);
    padding: 6px;
    overflow-y: auto;
  }}
  .card::-webkit-scrollbar {{ width: 5px; }}
  .card::-webkit-scrollbar-track {{ background: transparent; }}
  .card::-webkit-scrollbar-thumb {{ background: var(--divider); border-radius: 3px; }}

  .item {{
    height: 33px;
    width: 100%;
    padding: 0 10px;
    border: none;
    border-radius: 8px;
    background: transparent;
    color: var(--text);
    font-size: 12.5px;
    font-weight: 500;
    display: flex;
    align-items: center;
    gap: 10px;
    cursor: pointer;
    text-align: left;
    flex-shrink: 0;
    transition: background 0.12s, color 0.12s;
  }}
  .item span {{
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }}
  .item svg {{ flex-shrink: 0; color: var(--muted); }}
  .item:hover {{ background: var(--hover-bg); }}
  .item:hover svg {{ color: var(--accent); }}
  .item.folder svg {{ color: #fbbf24; }}
  .item.accent svg {{ color: var(--accent); }}
  .item.danger {{ color: var(--danger); }}
  .item.danger svg {{ color: var(--danger); }}
  .item.danger:hover {{ background: var(--danger-hover); }}

  .sep {{
    height: 1px;
    background: var(--divider);
    margin: 5px 4px;
    flex-shrink: 0;
  }}
  .sec-label {{
    font-size: 10.5px;
    font-weight: 700;
    letter-spacing: 0.45px;
    text-transform: uppercase;
    color: var(--muted);
    padding: 4px 10px 3px;
    flex-shrink: 0;
  }}
  .folder-list {{
    max-height: 165px;
    overflow-y: auto;
    display: flex;
    flex-direction: column;
    gap: 1px;
  }}
  .folder-list::-webkit-scrollbar {{ width: 4px; }}
  .folder-list::-webkit-scrollbar-thumb {{ background: var(--divider); border-radius: 2px; }}
</style>
</head>
<body>
  <div class="card" id="card"></div>
  <script>
    const DATA = {payload_json};
    const ICONS = {{
      newTab: '<svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M18 13v6a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V8a2 2 0 0 1 2-2h6"/><polyline points="15 3 21 3 21 9"/><line x1="10" y1="14" x2="21" y2="3"/></svg>',
      folder: '<svg width="14" height="14" viewBox="0 0 24 24" fill="currentColor"><path d="M10 4H4c-1.1 0-2 .9-2 2v12c0 1.1.9 2 2 2h16c1.1 0 2-.9 2-2V8c0-1.1-.9-2-2-2h-8l-2-2z"/></svg>',
      plus: '<svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.2" stroke-linecap="round"><line x1="12" y1="5" x2="12" y2="19"/><line x1="5" y1="12" x2="19" y2="12"/></svg>',
      trash: '<svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><polyline points="3 6 5 6 21 6"/><path d="M19 6l-1 14a2 2 0 0 1-2 2H8a2 2 0 0 1-2-2L5 6"/><path d="M10 11v6"/><path d="M14 11v6"/><path d="M9 6V4a1 1 0 0 1 1-1h4a1 1 0 0 1 1 1v2"/></svg>',
      bookmark: '<svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="m19 21-7-4-7 4V5a2 2 0 0 1 2-2h10a2 2 0 0 1 2 2z"/></svg>'
    }};

    function send(payload) {{
      if (window.ipc) window.ipc.postMessage(JSON.stringify(payload));
    }}

    window.addEventListener('contextmenu', (e) => e.preventDefault());
    window.addEventListener('keydown', (e) => {{
      if (e.key === 'Escape') send({{ type: 'close_folder_popup' }});
    }});

    document.body.classList.toggle('light', !DATA.dark_mode);
    const card = document.getElementById('card');

    function addBtn(icon, label, cls, onClick) {{
      const b = document.createElement('button');
      b.className = 'item' + (cls ? ' ' + cls : '');
      b.innerHTML = icon + '<span></span>';
      b.querySelector('span').textContent = label;
      b.onclick = onClick;
      return b;
    }}
    function addSep() {{
      const s = document.createElement('div');
      s.className = 'sep';
      card.appendChild(s);
    }}
    function addSec(text) {{
      const l = document.createElement('div');
      l.className = 'sec-label';
      l.textContent = text;
      card.appendChild(l);
    }}

    const m = DATA.menu;
    if (m.kind === 'bookmark') {{
      card.appendChild(addBtn(ICONS.newTab, 'Mở trong tab mới', '', () => {{
        send({{ type: 'folder_open_url', url: m.url, new_tab: true }});
      }}));
      addSep();
      addSec('Thêm vào thư mục');
      if (m.folders && m.folders.length > 0) {{
        const fl = document.createElement('div');
        fl.className = 'folder-list';
        for (const f of m.folders) {{
          fl.appendChild(addBtn(ICONS.folder, f, 'folder', () => {{
            send({{ type: 'move_bookmark_to_folder', url: m.url, folder: f }});
            send({{ type: 'close_folder_popup' }});
          }}));
        }}
        card.appendChild(fl);
      }}
      card.appendChild(addBtn(ICONS.plus, 'Tạo thư mục mới & thêm vào...', 'accent', () => {{
        send({{ type: 'prompt_new_folder', move_url: m.url }});
      }}));
      addSep();
      card.appendChild(addBtn(ICONS.trash, 'Xóa dấu trang', 'danger', () => {{
        send({{ type: 'remove_bookmark', url: m.url }});
        send({{ type: 'close_folder_popup' }});
      }}));
    }} else if (m.kind === 'folder') {{
      card.appendChild(addBtn(ICONS.plus, 'Thêm trang hiện tại vào "' + m.folder + '"', 'accent', () => {{
        send({{ type: 'folder_add_current', folder: m.folder }});
      }}));
      addSep();
      card.appendChild(addBtn(ICONS.folder, 'Tạo thư mục mới...', 'folder', () => {{
        send({{ type: 'prompt_new_folder', move_url: null }});
      }}));
      card.appendChild(addBtn(ICONS.trash, 'Xóa thư mục "' + m.folder + '"', 'danger', () => {{
        send({{ type: 'delete_folder', name: m.folder }});
      }}));
    }} else if (m.kind === 'bar') {{
      card.appendChild(addBtn(ICONS.plus, 'Thêm trang hiện tại vào thanh dấu trang', 'accent', () => {{
        send({{ type: 'add_current_to_folder', folder: null }});
      }}));
      if (m.folders && m.folders.length > 0) {{
        addSep();
        addSec('Thêm trang hiện tại vào thư mục');
        const fl = document.createElement('div');
        fl.className = 'folder-list';
        for (const f of m.folders) {{
          fl.appendChild(addBtn(ICONS.folder, f, 'folder', () => {{
            send({{ type: 'folder_add_current', folder: f }});
          }}));
        }}
        card.appendChild(fl);
      }}
      addSep();
      card.appendChild(addBtn(ICONS.folder, 'Tạo thư mục mới...', 'folder', () => {{
        send({{ type: 'prompt_new_folder', move_url: null }});
      }}));
      card.appendChild(addBtn(ICONS.bookmark, 'Quản lý dấu trang', '', () => {{
        send({{ type: 'close_folder_popup' }});
        send({{ type: 'open_internal', page: 'rustchrome://bookmarks' }});
      }}));
    }}
  </script>
</body>
</html>"##
    )
}

#[derive(Debug, Clone, serde::Serialize)]
pub struct SuggestItem {
    pub kind: String, // "bookmark" | "history" | "search_history" | "search" | "url"
    pub title: String,
    pub subtitle: String,
    pub value: String, // input/url to navigate to
}

pub fn omnibox_suggest_popup_html(items: &[SuggestItem], dark_mode: bool) -> String {
    let payload = serde_json::json!({
        "dark_mode": dark_mode,
        "items": items,
        "selected": serde_json::Value::Null,
    });
    let payload_json = serde_json::to_string(&payload)
        .unwrap_or_else(|_| "{}".to_string())
        .replace("</", "<\\/");

    format!(
        r##"<!DOCTYPE html>
<html lang="vi">
<head>
<meta charset="UTF-8" />
<style>
  :root {{
    --card-bg: #101520;
    --card-border: rgba(168, 206, 255, 0.26);
    --divider: rgba(168, 206, 255, 0.12);
    --text: #eef4ff;
    --muted: #8f9db6;
    --hover-bg: rgba(124, 179, 255, 0.14);
    --icon-box: rgba(255, 255, 255, 0.06);
    --accent: #7cb3ff;
    --star: #fbbf24;
    --danger: #f87171;
    --danger-hover: rgba(239, 68, 68, 0.16);
  }}
  body.light {{
    --card-bg: #ffffff;
    --card-border: rgba(15, 65, 160, 0.22);
    --divider: rgba(15, 65, 160, 0.11);
    --text: #141b29;
    --muted: #5a6880;
    --hover-bg: rgba(26, 104, 235, 0.09);
    --icon-box: #eef4fc;
    --accent: #1a68eb;
    --star: #eab308;
    --danger: #dc2626;
    --danger-hover: rgba(220, 38, 38, 0.1);
  }}
  * {{ box-sizing: border-box; margin: 0; padding: 0; user-select: none; }}
  html, body {{
    width: 100%;
    height: 100%;
    overflow: hidden;
    background: var(--card-bg);
    font-family: 'Segoe UI Variable Text', 'Segoe UI', system-ui, -apple-system, sans-serif;
    color: var(--text);
    -webkit-font-smoothing: antialiased;
  }}
  .card {{
    width: 100%;
    height: 100%;
    background: var(--card-bg);
    border: 1px solid var(--card-border);
    padding: 6px;
    display: flex;
    flex-direction: column;
    gap: 2px;
    overflow-y: auto;
  }}
  .card::-webkit-scrollbar {{ width: 5px; }}
  .card::-webkit-scrollbar-thumb {{ background: var(--divider); border-radius: 3px; }}

  .row {{
    height: 38px;
    padding: 0 8px 0 10px;
    border-radius: 9px;
    display: flex;
    align-items: center;
    gap: 10px;
    cursor: pointer;
    flex-shrink: 0;
    transition: background 0.1s ease;
  }}
  .row:hover, .row.selected {{ background: var(--hover-bg); }}

  .ico {{
    width: 24px;
    height: 24px;
    border-radius: 7px;
    background: var(--icon-box);
    display: flex;
    align-items: center;
    justify-content: center;
    color: var(--muted);
    flex-shrink: 0;
  }}
  .ico img {{ width: 15px; height: 15px; border-radius: 3px; object-fit: contain; }}
  .ico.star {{ color: var(--star); }}
  .ico.search {{ color: var(--accent); }}

  .text-wrap {{
    flex: 1;
    min-width: 0;
    display: flex;
    align-items: baseline;
    gap: 8px;
    overflow: hidden;
  }}
  .title {{
    font-size: 13px;
    font-weight: 500;
    color: var(--text);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    flex-shrink: 1;
  }}
  .sub {{
    font-size: 12px;
    color: var(--muted);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    flex-shrink: 2;
  }}
  .tag {{
    font-size: 10.5px;
    font-weight: 600;
    color: var(--accent);
    background: var(--icon-box);
    padding: 2px 7px;
    border-radius: 999px;
    flex-shrink: 0;
  }}
  .del-btn {{
    width: 22px;
    height: 22px;
    border-radius: 6px;
    border: none;
    background: transparent;
    color: var(--muted);
    display: flex;
    align-items: center;
    justify-content: center;
    cursor: pointer;
    opacity: 0;
    flex-shrink: 0;
    transition: opacity 0.1s, background 0.1s, color 0.1s;
  }}
  .row:hover .del-btn, .row.selected .del-btn {{ opacity: 1; }}
  .del-btn:hover {{ background: var(--danger-hover); color: var(--danger); }}
</style>
</head>
<body>
  <div class="card" id="card"></div>
  <script>
    const INITIAL = {payload_json};
    const ICONS = {{
      search: '<svg width="13" height="13" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.2" stroke-linecap="round"><circle cx="11" cy="11" r="7"/><line x1="21" y1="21" x2="16.65" y2="16.65"/></svg>',
      clock: '<svg width="13" height="13" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round"><circle cx="12" cy="12" r="9"/><polyline points="12 7 12 12 15.5 14"/></svg>',
      globe: '<svg width="13" height="13" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.9"><circle cx="12" cy="12" r="9"/><path d="M3 12h18"/><path d="M12 3a14 14 0 0 1 0 18"/><path d="M12 3a14 14 0 0 0 0 18"/></svg>',
      star: '<svg width="13" height="13" viewBox="0 0 24 24" fill="currentColor"><polygon points="12 2 15.09 8.26 22 9.27 17 14.14 18.18 21.02 12 17.77 5.82 21.02 7 14.14 2 9.27 8.91 8.26 12 2"/></svg>',
      close: '<svg width="12" height="12" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.2" stroke-linecap="round"><line x1="18" y1="6" x2="6" y2="18"/><line x1="6" y1="6" x2="18" y2="18"/></svg>'
    }};

    function send(payload) {{
      if (window.ipc) window.ipc.postMessage(JSON.stringify(payload));
    }}
    function favOf(rawUrl) {{
      try {{
        const u = new URL(rawUrl);
        if (u.protocol === 'http:' || u.protocol === 'https:') {{
          return 'https://www.google.com/s2/favicons?domain=' + encodeURIComponent(u.hostname) + '&sz=32';
        }}
      }} catch (_) {{}}
      return null;
    }}

    window.addEventListener('contextmenu', (e) => e.preventDefault());
    window.addEventListener('keydown', (e) => {{
      if (e.key === 'Escape') send({{ type: 'close_folder_popup' }});
    }});

    let lastData = INITIAL;

    window.__setSelected = function(idx) {{
      const rows = document.querySelectorAll('.row');
      rows.forEach((r, i) => r.classList.toggle('selected', i === idx));
    }};

    window.__renderSuggestions = function(data) {{
      lastData = data;
      document.body.classList.toggle('light', !data.dark_mode);
      const card = document.getElementById('card');
      card.innerHTML = '';

      const items = data.items || [];
      items.forEach((item, idx) => {{
        const row = document.createElement('div');
        row.className = 'row' + (data.selected === idx ? ' selected' : '');
        row.onmousedown = (e) => {{
          e.preventDefault();
          send({{ type: 'omnibox_pick', value: item.value }});
        }};

        const ico = document.createElement('div');
        ico.className = 'ico';
        if (item.kind === 'search') {{
          ico.classList.add('search');
          ico.innerHTML = ICONS.search;
        }} else if (item.kind === 'search_history') {{
          ico.innerHTML = ICONS.clock;
        }} else if (item.kind === 'url') {{
          ico.classList.add('search');
          ico.innerHTML = ICONS.globe;
        }} else {{
          const fav = favOf(item.value);
          if (fav) {{
            const img = document.createElement('img');
            img.src = fav;
            img.onerror = () => {{ ico.innerHTML = item.kind === 'bookmark' ? ICONS.star : ICONS.globe; }};
            ico.appendChild(img);
          }} else {{
            ico.innerHTML = item.kind === 'bookmark' ? ICONS.star : ICONS.globe;
          }}
        }}

        const tw = document.createElement('div');
        tw.className = 'text-wrap';
        const t = document.createElement('span');
        t.className = 'title';
        t.textContent = item.title;
        tw.appendChild(t);
        if (item.subtitle) {{
          const s = document.createElement('span');
          s.className = 'sub';
          s.textContent = '— ' + item.subtitle;
          tw.appendChild(s);
        }}

        row.appendChild(ico);
        row.appendChild(tw);

        if (item.kind === 'bookmark') {{
          const tag = document.createElement('span');
          tag.className = 'tag';
          tag.textContent = 'Dấu trang';
          row.appendChild(tag);
        }} else if (item.kind === 'search_history') {{
          const del = document.createElement('button');
          del.className = 'del-btn';
          del.title = 'Xóa gợi ý này';
          del.innerHTML = ICONS.close;
          del.onmousedown = (e) => {{
            e.preventDefault();
            e.stopPropagation();
            send({{ type: 'remove_search_history', query: item.value }});
          }};
          row.appendChild(del);
        }}

        card.appendChild(row);
      }});
    }};

    window.__renderSuggestions(INITIAL);
  </script>
</body>
</html>"##
    )
}
