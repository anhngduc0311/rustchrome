#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod chrome_ui;
mod context_menu;
mod extensions;
mod folder_popup;
mod icon;
mod pages;
mod storage;
mod sync;

use chrome_ui::{chrome_ui_html, CHROME_BAR_HEIGHT};
use extensions::{extract_cws_extension_id, ExtensionInfo};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use storage::{normalize_input, Bookmark, BrowserData};
#[cfg(target_os = "windows")]
use tao::platform::windows::WindowBuilderExtWindows;
use tao::{
    dpi::{LogicalPosition, LogicalSize},
    event::{Event, WindowEvent},
    event_loop::{ControlFlow, EventLoopBuilder, EventLoopProxy},
    window::{Window, WindowBuilder},
};
#[cfg(target_os = "windows")]
use wry::WebViewBuilderExtWindows;
use wry::{PageLoadEvent, Rect, WebView, WebViewBuilder};

const SHORTCUTS_SCRIPT: &str = r#"
(function() {
  if (window.__rustchromeShortcutsInstalled) return;
  window.__rustchromeShortcutsInstalled = true;
  window.addEventListener('keydown', function(e) {
    const ctrl = e.ctrlKey || e.metaKey;
    const key = (e.key || '').toLowerCase();
    if (ctrl && e.shiftKey && key === 'n') {
      e.preventDefault();
      window.ipc && window.ipc.postMessage(JSON.stringify({ type: 'new_incognito_tab', url: 'rustchrome://newtab' }));
    } else if (ctrl && key === 't') {
      e.preventDefault();
      window.ipc && window.ipc.postMessage(JSON.stringify({ type: 'new_tab', url: 'rustchrome://newtab' }));
    } else if (ctrl && key === 'w') {
      e.preventDefault();
      window.ipc && window.ipc.postMessage(JSON.stringify({ type: 'close_active_tab' }));
    } else if (ctrl && key === 'l') {
      e.preventDefault();
      window.ipc && window.ipc.postMessage(JSON.stringify({ type: 'focus_omnibox' }));
    } else if ((ctrl && key === 'r') || e.key === 'F5') {
      e.preventDefault();
      window.ipc && window.ipc.postMessage(JSON.stringify({ type: 'reload' }));
    } else if (ctrl && key === 'd') {
      e.preventDefault();
      window.ipc && window.ipc.postMessage(JSON.stringify({ type: 'toggle_bookmark' }));
    } else if (ctrl && key === 'h') {
      e.preventDefault();
      window.ipc && window.ipc.postMessage(JSON.stringify({ type: 'open_internal', page: 'rustchrome://history' }));
    } else if (e.key === 'F12') {
      e.preventDefault();
      window.ipc && window.ipc.postMessage(JSON.stringify({ type: 'toggle_devtools' }));
    }
  }, true);
  window.addEventListener('mousedown', function() {
    if (!window.__isChromeUi && window.ipc) {
      window.ipc.postMessage(JSON.stringify({ type: 'close_folder_popup' }));
    }
  }, true);

  // Sync SPA URL changes (YouTube, GitHub, Facebook, ChatGPT, etc.) to the omnibox
  if (!window.__isChromeUi) {
    let lastHref = location.href;
    function notifyUrl() {
      const cur = location.href;
      if (cur !== lastHref && (cur.startsWith('http://') || cur.startsWith('https://'))) {
        lastHref = cur;
        window.ipc && window.ipc.postMessage(JSON.stringify({ type: 'spa_url_changed', url: cur }));
      }
    }
    const origPush = history.pushState;
    if (origPush) {
      history.pushState = function() {
        const res = origPush.apply(this, arguments);
        notifyUrl();
        return res;
      };
    }
    const origReplace = history.replaceState;
    if (origReplace) {
      history.replaceState = function() {
        const res = origReplace.apply(this, arguments);
        notifyUrl();
        return res;
      };
    }
    window.addEventListener('popstate', notifyUrl);
    window.addEventListener('hashchange', notifyUrl);
  }
})();
"#;

#[derive(Debug, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
enum IpcCommand {
    UiReady,
    NewTab { url: Option<String> },
    NewIncognitoTab { url: Option<String> },
    SwitchTab { id: usize },
    CloseTab { id: usize },
    CloseActiveTab,
    Navigate { input: String },
    ContentNavigate { input: String },
    Back,
    Forward,
    Reload,
    ToggleBookmark,
    RemoveBookmark { url: String },
    ClearHistory,
    OpenInternal { page: String },
    ZoomDelta { delta: f64 },
    ZoomReset,
    ToggleTheme,
    ToggleDevtools,
    FocusOmnibox,
    InstallExtensionFromUrl { input: String },
    InstallUnpackedExtension,
    ToggleExtension { id: String, enabled: bool },
    RemoveExtension { id: String },
    WindowDrag,
    WindowMinimize,
    WindowToggleMaximize,
    WindowClose,
    ImportBookmarksHtml,
    ExportBookmarksHtml,
    OpenFolderMenu { folder: String, x: Option<f64> },
    OpenOverflowMenu { keys: Vec<String>, x: Option<f64> },
    CloseFolderPopup,
    FolderOpenUrl { url: String, new_tab: bool },
    FolderAddCurrent { folder: String },
    AddCurrentToFolder { folder: Option<String> },
    PromptNewFolder { move_url: Option<String> },
    FolderContextMenu { folder: String, x: Option<f64> },
    BookmarkContextMenu { url: String, x: Option<f64> },
    BarContextMenu { x: Option<f64> },
    CreateFolder { name: String, move_url: Option<String> },
    DeleteFolder { name: String },
    MoveBookmarkToFolder { url: String, folder: Option<String> },
    ReorderBookmark { from_url: String, to_url: String, after: bool },
    ReorderFolder { from_folder: String, to_folder: String, after: bool },
    ReorderBarItem { from_key: String, to_key: String, after: bool },
    OmniboxSuggest { query: String, x: f64, w: f64 },
    OmniboxMoveSelection { delta: i32 },
    OmniboxPick { value: String },
    RemoveSearchHistory { query: String },
    SpaUrlChanged { url: String },
    SaveSyncConfig { url: String, secret: String, auto_sync: bool },
    SyncNow,
    SyncForcePush,
    SyncForcePull,
}

enum UserEvent {
    Ipc(IpcCommand),
    TabTitleChanged { tab_id: usize, title: String },
    TabPageLoad { tab_id: usize, event: PageLoadEvent, url: String },
    TabNewWindow { url: String, incognito: bool },
    ExtensionExtracted { result: Result<PathBuf, String> },
    ExtensionAdded { result: Result<ExtensionInfo, String> },
    ExtensionsListed { list: Vec<ExtensionInfo> },
    ExtensionStatus { message: String, is_error: bool },
    SyncFinished { result: Result<sync::SyncOutcome, String>, silent: bool },
}

#[derive(Serialize)]
struct TabStateDto {
    id: usize,
    title: String,
    url: String,
    is_loading: bool,
    zoom: f64,
    incognito: bool,
}

#[derive(Serialize)]
struct UiStateDto {
    tabs: Vec<TabStateDto>,
    active_tab_id: usize,
    is_bookmarked: bool,
    bookmarks: Vec<Bookmark>,
    bookmark_folders: Vec<String>,
    bar_order: Vec<String>,
    dark_mode: bool,
    cws_extension_id: Option<String>,
    extension_installing: bool,
    extension_count: usize,
}

struct Tab {
    id: usize,
    title: String,
    url: String,
    is_loading: bool,
    zoom: f64,
    incognito: bool,
    webview: WebView,
}

struct ExtState {
    installed: Vec<ExtensionInfo>,
    installing: bool,
    status_msg: Option<String>,
    status_is_error: bool,
    sync_msg: Option<String>,
    sync_is_error: bool,
}

impl Default for ExtState {
    fn default() -> Self {
        Self {
            installed: Vec::new(),
            installing: false,
            status_msg: None,
            status_is_error: false,
            sync_msg: None,
            sync_is_error: false,
        }
    }
}

fn trigger_auto_push(data: &BrowserData, proxy: EventLoopProxy<UserEvent>) {
    if !data.sync.auto_sync || data.sync.url.trim().is_empty() {
        return;
    }
    let url = data.sync.url.clone();
    let secret = data.sync.secret.clone();
    let payload = data.to_sync_payload();
    std::thread::spawn(move || {
        let res = sync::push_bookmarks(&url, &secret, &payload).map(sync::SyncOutcome::Pushed);
        let _ = proxy.send_event(UserEvent::SyncFinished {
            result: res,
            silent: true,
        });
    });
}

fn content_bounds(window: &Window) -> Rect {
    let scale = window.scale_factor();
    let size = window.inner_size().to_logical::<f64>(scale);
    let width = size.width.max(200.0);
    let height = (size.height - CHROME_BAR_HEIGHT as f64).max(100.0);
    Rect {
        position: LogicalPosition::new(0.0, CHROME_BAR_HEIGHT as f64).into(),
        size: LogicalSize::new(width, height).into(),
    }
}

fn chrome_bounds(window: &Window) -> Rect {
    let scale = window.scale_factor();
    let size = window.inner_size().to_logical::<f64>(scale);
    let width = size.width.max(200.0);
    Rect {
        position: LogicalPosition::new(0.0, 0.0).into(),
        size: LogicalSize::new(width, CHROME_BAR_HEIGHT as f64).into(),
    }
}

fn should_allow_native_popup(raw_url: &str) -> bool {
    let trimmed = raw_url.trim();
    if trimmed.is_empty() || trimmed.eq_ignore_ascii_case("about:blank") {
        return true;
    }
    let lower = trimmed.to_lowercase();
    if let Ok(parsed) = url::Url::parse(trimmed) {
        if let Some(host) = parsed.host_str() {
            let h = host.to_lowercase();
            let auth_hosts = [
                "accounts.google.com",
                "accounts.youtube.com",
                "appleid.apple.com",
                "login.microsoftonline.com",
                "login.live.com",
                "oauth.zaloapp.com",
                "id.zalo.me",
            ];
            if auth_hosts.iter().any(|ah| h == *ah || h.ends_with(&format!(".{ah}"))) {
                return true;
            }
            if (h.ends_with("facebook.com") && (lower.contains("/dialog/oauth") || lower.contains("/login")))
                || (h.ends_with("github.com") && lower.contains("/login/oauth"))
                || (h.ends_with("discord.com") && lower.contains("/oauth"))
            {
                return true;
            }
        }
    }
    lower.contains("/gsi/")
        || lower.contains("/oauth")
        || lower.contains("/__/auth/")
        || lower.contains("redirect_uri=")
        || lower.contains("client_id=")
}

fn create_tab(
    id: usize,
    initial_url: &str,
    incognito: bool,
    window: &Window,
    proxy: EventLoopProxy<UserEvent>,
    data: &BrowserData,
    ext_state: &ExtState,
) -> wry::Result<Tab> {
    let ipc_proxy = proxy.clone();
    let title_proxy = proxy.clone();
    let load_proxy = proxy.clone();
    let new_win_proxy = proxy.clone();

    let mut builder = WebViewBuilder::new()
        .with_bounds(content_bounds(window))
        .with_devtools(true)
        .with_incognito(incognito)
        .with_initialization_script(SHORTCUTS_SCRIPT)
        .with_ipc_handler(move |req| {
            if let Ok(cmd) = serde_json::from_str::<IpcCommand>(req.body()) {
                let _ = ipc_proxy.send_event(UserEvent::Ipc(cmd));
            }
        })
        .with_document_title_changed_handler(move |title| {
            let _ = title_proxy.send_event(UserEvent::TabTitleChanged { tab_id: id, title });
        })
        .with_on_page_load_handler(move |event, url| {
            let _ = load_proxy.send_event(UserEvent::TabPageLoad {
                tab_id: id,
                event,
                url,
            });
        })
        .with_new_window_req_handler(move |url| {
            if should_allow_native_popup(&url) {
                return true;
            }
            let _ = new_win_proxy.send_event(UserEvent::TabNewWindow { url, incognito });
            false
        });

    #[cfg(target_os = "windows")]
    {
        builder = builder.with_browser_extensions_enabled(true);
    }

    let (title, url) = match initial_url {
        "rustchrome://newtab" => {
            if incognito {
                builder = builder.with_html(pages::incognito_tab_html());
                ("Tab ẩn danh".to_string(), "rustchrome://newtab".to_string())
            } else {
                builder = builder.with_html(pages::new_tab_html(&data.bookmarks, data.dark_mode));
                ("Tab mới".to_string(), "rustchrome://newtab".to_string())
            }
        }
        "rustchrome://history" => {
            builder = builder.with_html(pages::history_html(&data.history, data.dark_mode));
            ("Lịch sử".to_string(), "rustchrome://history".to_string())
        }
        "rustchrome://bookmarks" => {
            builder = builder.with_html(pages::bookmarks_html(
                &data.bookmarks,
                &data.bookmark_folders,
                &data.sync,
                ext_state.sync_msg.as_deref(),
                ext_state.sync_is_error,
                data.dark_mode,
            ));
            ("Dấu trang".to_string(), "rustchrome://bookmarks".to_string())
        }
        "rustchrome://extensions" => {
            builder = builder.with_html(pages::extensions_html(
                &ext_state.installed,
                ext_state.status_msg.as_deref(),
                ext_state.status_is_error,
                data.dark_mode,
            ));
            (
                "Tiện ích mở rộng".to_string(),
                "rustchrome://extensions".to_string(),
            )
        }
        other => {
            builder = builder.with_url(other);
            (other.to_string(), other.to_string())
        }
    };

    let webview = builder.build_as_child(window)?;

    Ok(Tab {
        id,
        title,
        url,
        is_loading: initial_url.starts_with("http"),
        zoom: 1.0,
        incognito,
        webview,
    })
}

fn load_in_tab(tab: &mut Tab, target: &str, data: &BrowserData, ext_state: &ExtState) {
    match target {
        "rustchrome://newtab" => {
            tab.url = "rustchrome://newtab".to_string();
            tab.is_loading = false;
            if tab.incognito {
                tab.title = "Tab ẩn danh".to_string();
                let _ = tab.webview.load_html(&pages::incognito_tab_html());
            } else {
                tab.title = "Tab mới".to_string();
                let _ = tab
                    .webview
                    .load_html(&pages::new_tab_html(&data.bookmarks, data.dark_mode));
            }
        }
        "rustchrome://history" => {
            tab.url = "rustchrome://history".to_string();
            tab.title = "Lịch sử".to_string();
            tab.is_loading = false;
            let _ = tab
                .webview
                .load_html(&pages::history_html(&data.history, data.dark_mode));
        }
        "rustchrome://bookmarks" => {
            tab.url = "rustchrome://bookmarks".to_string();
            tab.title = "Dấu trang".to_string();
            tab.is_loading = false;
            let _ = tab.webview.load_html(&pages::bookmarks_html(
                &data.bookmarks,
                &data.bookmark_folders,
                &data.sync,
                ext_state.sync_msg.as_deref(),
                ext_state.sync_is_error,
                data.dark_mode,
            ));
        }
        "rustchrome://extensions" => {
            tab.url = "rustchrome://extensions".to_string();
            tab.title = "Tiện ích mở rộng".to_string();
            tab.is_loading = false;
            let _ = tab.webview.load_html(&pages::extensions_html(
                &ext_state.installed,
                ext_state.status_msg.as_deref(),
                ext_state.status_is_error,
                data.dark_mode,
            ));
        }
        url => {
            tab.url = url.to_string();
            tab.is_loading = true;
            let _ = tab.webview.load_url(url);
        }
    }
}

fn sync_ui(
    chrome_wv: &WebView,
    tabs: &[Tab],
    active_tab_id: usize,
    data: &BrowserData,
    ext_state: &ExtState,
) {
    let active_url = tabs
        .iter()
        .find(|t| t.id == active_tab_id)
        .map(|t| t.url.as_str())
        .unwrap_or("");

    let state = UiStateDto {
        tabs: tabs
            .iter()
            .map(|t| TabStateDto {
                id: t.id,
                title: t.title.clone(),
                url: t.url.clone(),
                is_loading: t.is_loading,
                zoom: t.zoom,
                incognito: t.incognito,
            })
            .collect(),
        active_tab_id,
        is_bookmarked: data.is_bookmarked(active_url),
        bookmarks: data.bookmarks.clone(),
        bookmark_folders: data.bookmark_folders.clone(),
        bar_order: data.bar_order.clone(),
        dark_mode: data.dark_mode,
        cws_extension_id: extract_cws_extension_id(active_url),
        extension_installing: ext_state.installing,
        extension_count: ext_state.installed.len(),
    };

    if let Ok(json) = serde_json::to_string(&state) {
        let script = format!("window.__updateState && window.__updateState({json});");
        let _ = chrome_wv.evaluate_script(&script);
    }
}

fn update_tab_visibility(tabs: &[Tab], active_tab_id: usize) {
    for tab in tabs {
        let _ = tab.webview.set_visible(tab.id == active_tab_id);
    }
}

fn build_omnibox_suggestions(query: &str, data: &BrowserData) -> Vec<folder_popup::SuggestItem> {
    let q = query.trim();
    let q_lower = q.to_lowercase();
    let mut out: Vec<folder_popup::SuggestItem> = Vec::new();
    let mut seen_vals: Vec<String> = Vec::new();

    if q.is_empty() {
        return out;
    }

    let mut push_unique = |item: folder_popup::SuggestItem| {
        if out.len() >= 5 {
            return;
        }
        let key = item.value.trim_end_matches('/').to_lowercase();
        if !seen_vals.contains(&key) {
            seen_vals.push(key);
            out.push(item);
        }
    };

    // 1. Primary action row: direct URL or Google Search
    let looks_like_url = !q.contains(' ')
        && (q_lower.starts_with("http://")
            || q_lower.starts_with("https://")
            || q_lower.starts_with("rustchrome://")
            || q_lower.starts_with("localhost")
            || q.contains('.'));
    if looks_like_url {
        push_unique(folder_popup::SuggestItem {
            kind: "url".into(),
            title: q.to_string(),
            subtitle: "Truy cập trang web".into(),
            value: q.to_string(),
        });
    } else {
        push_unique(folder_popup::SuggestItem {
            kind: "search".into(),
            title: q.to_string(),
            subtitle: "Tìm kiếm trên Google".into(),
            value: q.to_string(),
        });
    }

    // 2. Matching past search queries
    for s in &data.search_history {
        if s.to_lowercase().contains(&q_lower) && !s.eq_ignore_ascii_case(q) {
            push_unique(folder_popup::SuggestItem {
                kind: "search_history".into(),
                title: s.clone(),
                subtitle: "Đã tìm trước đó".into(),
                value: s.clone(),
            });
        }
    }

    // 3. Matching Bookmarks
    for bm in &data.bookmarks {
        if bm.title.to_lowercase().contains(&q_lower) || bm.url.to_lowercase().contains(&q_lower) {
            push_unique(folder_popup::SuggestItem {
                kind: "bookmark".into(),
                title: bm.title.clone(),
                subtitle: bm.url.clone(),
                value: bm.url.clone(),
            });
        }
    }

    // 4. Matching History URLs
    for h in &data.history {
        if h.title.to_lowercase().contains(&q_lower) || h.url.to_lowercase().contains(&q_lower) {
            push_unique(folder_popup::SuggestItem {
                kind: "history".into(),
                title: h.title.clone(),
                subtitle: h.url.clone(),
                value: h.url.clone(),
            });
        }
    }

    out
}

fn focus_omnibox(chrome_wv: &WebView) {
    let _ = chrome_wv.focus();
    let _ = chrome_wv.evaluate_script("window.__focusOmnibox && window.__focusOmnibox();");
}

fn refresh_internal_tabs(tabs: &mut [Tab], data: &BrowserData, ext_state: &ExtState) {
    for tab in tabs.iter_mut() {
        if tab.url.starts_with("rustchrome://") {
            let url = tab.url.clone();
            load_in_tab(tab, &url, data, ext_state);
        }
    }
}

fn request_extension_list(webview: &WebView, proxy: EventLoopProxy<UserEvent>) {
    #[cfg(target_os = "windows")]
    extensions::list_extensions(webview, move |list| {
        let _ = proxy.send_event(UserEvent::ExtensionsListed { list });
    });
}

fn handle_menu_action(
    action: context_menu::ContextMenuAction,
    window: &Window,
    chrome_webview: &WebView,
    tabs: &mut Vec<Tab>,
    active_tab_id: &mut usize,
    next_tab_id: &mut usize,
    data: &mut BrowserData,
    ext_state: &mut ExtState,
    proxy: EventLoopProxy<UserEvent>,
) {
    match action {
        context_menu::ContextMenuAction::OpenUrl(url) => {
            if let Some(tab) = tabs.iter_mut().find(|t| t.id == *active_tab_id) {
                load_in_tab(tab, &url, data, ext_state);
            }
            sync_ui(chrome_webview, tabs, *active_tab_id, data, ext_state);
        }
        context_menu::ContextMenuAction::OpenUrlNewTab(url) => {
            let inherit_incog = tabs
                .iter()
                .find(|t| t.id == *active_tab_id)
                .map(|t| t.incognito)
                .unwrap_or(false);
            if let Ok(tab) = create_tab(*next_tab_id, &url, inherit_incog, window, proxy, data, ext_state) {
                *active_tab_id = tab.id;
                *next_tab_id += 1;
                tabs.push(tab);
                update_tab_visibility(tabs, *active_tab_id);
                sync_ui(chrome_webview, tabs, *active_tab_id, data, ext_state);
            }
        }
        context_menu::ContextMenuAction::AddCurrentToFolder(folder) => {
            if let Some(tab) = tabs.iter().find(|t| t.id == *active_tab_id) {
                data.add_or_move_bookmark(tab.title.clone(), tab.url.clone(), folder);
                refresh_internal_tabs(tabs, data, ext_state);
                sync_ui(chrome_webview, tabs, *active_tab_id, data, ext_state);
            }
        }
        context_menu::ContextMenuAction::MoveBookmarkToFolder { url, folder } => {
            data.move_bookmark_to_folder(&url, folder);
            refresh_internal_tabs(tabs, data, ext_state);
            sync_ui(chrome_webview, tabs, *active_tab_id, data, ext_state);
        }
        context_menu::ContextMenuAction::PromptNewFolder { move_url } => {
            let arg = match move_url {
                Some(u) => serde_json::to_string(&u).unwrap_or_else(|_| "null".into()),
                None => "null".to_string(),
            };
            let _ = chrome_webview.focus();
            let _ = chrome_webview
                .evaluate_script(&format!("window.__promptNewFolder && window.__promptNewFolder({arg});"));
        }
        context_menu::ContextMenuAction::RemoveBookmark(url) => {
            data.remove_bookmark(&url);
            refresh_internal_tabs(tabs, data, ext_state);
            sync_ui(chrome_webview, tabs, *active_tab_id, data, ext_state);
        }
        context_menu::ContextMenuAction::DeleteFolder(name) => {
            data.delete_folder(&name);
            refresh_internal_tabs(tabs, data, ext_state);
            sync_ui(chrome_webview, tabs, *active_tab_id, data, ext_state);
        }
        context_menu::ContextMenuAction::OpenBookmarkManager => {
            if let Some(tab) = tabs.iter_mut().find(|t| t.id == *active_tab_id) {
                load_in_tab(tab, "rustchrome://bookmarks", data, ext_state);
                window.set_title("Dấu trang - RustChrome");
            }
            sync_ui(chrome_webview, tabs, *active_tab_id, data, ext_state);
        }
    }
}

fn main() -> wry::Result<()> {
    let event_loop = EventLoopBuilder::<UserEvent>::with_user_event().build();
    let proxy = event_loop.create_proxy();

    let app_icon = icon::create_window_icon();
    let mut win_builder = WindowBuilder::new()
        .with_title("RustChrome")
        .with_decorations(false)
        .with_resizable(true)
        .with_window_icon(app_icon.clone())
        .with_inner_size(LogicalSize::new(1280.0, 820.0))
        .with_min_inner_size(LogicalSize::new(640.0, 480.0));

    #[cfg(target_os = "windows")]
    {
        win_builder = win_builder
            .with_undecorated_shadow(true)
            .with_taskbar_icon(app_icon);
    }

    let window = win_builder
        .build(&event_loop)
        .expect("Failed to create browser window");

    let mut data = BrowserData::load();
    let mut ext_state = ExtState::default();

    // Top Chrome Shell WebView
    let ui_proxy = proxy.clone();
    let mut chrome_builder = WebViewBuilder::new()
        .with_bounds(chrome_bounds(&window))
        .with_html(chrome_ui_html())
        .with_initialization_script(SHORTCUTS_SCRIPT)
        .with_ipc_handler(move |req| {
            if let Ok(cmd) = serde_json::from_str::<IpcCommand>(req.body()) {
                let _ = ui_proxy.send_event(UserEvent::Ipc(cmd));
            }
        });

    #[cfg(target_os = "windows")]
    {
        chrome_builder = chrome_builder.with_browser_extensions_enabled(true);
    }

    let chrome_webview = chrome_builder.build_as_child(&window)?;
    request_extension_list(&chrome_webview, proxy.clone());

    // Startup auto-sync (2-way) if enabled
    if data.sync.auto_sync && !data.sync.url.trim().is_empty() {
        let sync_url = data.sync.url.clone();
        let sync_secret = data.sync.secret.clone();
        let local_payload = data.to_sync_payload();
        let sync_proxy = proxy.clone();
        std::thread::spawn(move || {
            let res = sync::sync_two_way(&sync_url, &sync_secret, local_payload);
            let _ = sync_proxy.send_event(UserEvent::SyncFinished {
                result: res,
                silent: true,
            });
        });
    }

    let mut folder_popup_wv: Option<WebView> = None;
    let mut open_folder: Option<String> = None;
    let mut omnibox_suggestions: Vec<folder_popup::SuggestItem> = Vec::new();
    let mut omnibox_selected: Option<usize> = None;
    let mut omnibox_last_query: String = String::new();
    let mut omnibox_last_rect: (f64, f64) = (160.0, 560.0);

    // Initial tab
    let mut next_tab_id: usize = 1;
    let first_tab = create_tab(
        next_tab_id,
        "rustchrome://newtab",
        false,
        &window,
        proxy.clone(),
        &data,
        &ext_state,
    )?;
    let mut active_tab_id = first_tab.id;
    next_tab_id += 1;
    let mut tabs = vec![first_tab];

    event_loop.run(move |event, _, control_flow| {
        *control_flow = ControlFlow::Wait;

        match event {
            Event::WindowEvent {
                event: WindowEvent::CloseRequested,
                ..
            } => {
                data.save();
                *control_flow = ControlFlow::Exit;
            }
            Event::WindowEvent {
                event: WindowEvent::Resized(_),
                ..
            } => {
                if open_folder.is_some() {
                    open_folder = None;
                    folder_popup_wv = None;
                    let _ = chrome_webview.evaluate_script(
                        "window.__setOpenFolder && window.__setOpenFolder(null);",
                    );
                }
                let _ = chrome_webview.set_bounds(chrome_bounds(&window));
                let c_bounds = content_bounds(&window);
                for tab in &tabs {
                    let _ = tab.webview.set_bounds(c_bounds);
                }
            }
            Event::UserEvent(user_event) => match user_event {
                UserEvent::TabTitleChanged { tab_id, title } => {
                    if let Some(tab) = tabs.iter_mut().find(|t| t.id == tab_id) {
                        if let Ok(actual_url) = tab.webview.url() {
                            if (actual_url.starts_with("http://") || actual_url.starts_with("https://"))
                                && actual_url != tab.url
                            {
                                tab.url = actual_url.clone();
                                if !tab.incognito {
                                    data.add_history(title.clone(), actual_url);
                                }
                            }
                        }
                        if !title.trim().is_empty() {
                            tab.title = title.clone();
                            if !tab.incognito {
                                data.update_latest_history_title(&tab.url, &title);
                            }
                        }
                        if tab.id == active_tab_id {
                            window.set_title(&format!("{} - RustChrome", tab.title));
                        }
                    }
                    sync_ui(&chrome_webview, &tabs, active_tab_id, &data, &ext_state);
                }
                UserEvent::TabPageLoad { tab_id, event, url } => {
                    if let Some(tab) = tabs.iter_mut().find(|t| t.id == tab_id) {
                        match event {
                            PageLoadEvent::Started => {
                                if url.starts_with("http://") || url.starts_with("https://") {
                                    tab.url = url.clone();
                                    tab.is_loading = true;
                                }
                            }
                            PageLoadEvent::Finished => {
                                tab.is_loading = false;
                                if url.starts_with("http://") || url.starts_with("https://") {
                                    tab.url = url.clone();
                                    if !tab.incognito {
                                        data.add_history(tab.title.clone(), url);
                                    }
                                } else if tab.id == active_tab_id && tab.url == "rustchrome://newtab" {
                                    focus_omnibox(&chrome_webview);
                                }
                            }
                        }
                    }
                    sync_ui(&chrome_webview, &tabs, active_tab_id, &data, &ext_state);
                }
                UserEvent::TabNewWindow { url, incognito } => {
                    let target = normalize_input(&url);
                    if let Ok(tab) = create_tab(
                        next_tab_id,
                        &target,
                        incognito,
                        &window,
                        proxy.clone(),
                        &data,
                        &ext_state,
                    ) {
                        active_tab_id = tab.id;
                        next_tab_id += 1;
                        tabs.push(tab);
                        update_tab_visibility(&tabs, active_tab_id);
                        sync_ui(&chrome_webview, &tabs, active_tab_id, &data, &ext_state);
                    }
                }
                UserEvent::ExtensionExtracted { result } => match result {
                    Ok(folder) => {
                        #[cfg(target_os = "windows")]
                        {
                            let add_proxy = proxy.clone();
                            extensions::add_extension(&chrome_webview, &folder, move |res| {
                                let _ = add_proxy.send_event(UserEvent::ExtensionAdded { result: res });
                            });
                        }
                    }
                    Err(err) => {
                        ext_state.installing = false;
                        ext_state.status_msg = Some(err);
                        ext_state.status_is_error = true;
                        refresh_internal_tabs(&mut tabs, &data, &ext_state);
                        sync_ui(&chrome_webview, &tabs, active_tab_id, &data, &ext_state);
                    }
                },
                UserEvent::ExtensionAdded { result } => {
                    ext_state.installing = false;
                    match result {
                        Ok(info) => {
                            ext_state.status_msg = Some(format!(
                                "Đã cài đặt thành công tiện ích: {} (ID: {})",
                                info.name, info.id
                            ));
                            ext_state.status_is_error = false;
                            request_extension_list(&chrome_webview, proxy.clone());
                        }
                        Err(err) => {
                            ext_state.status_msg = Some(err);
                            ext_state.status_is_error = true;
                        }
                    }
                    refresh_internal_tabs(&mut tabs, &data, &ext_state);
                    sync_ui(&chrome_webview, &tabs, active_tab_id, &data, &ext_state);
                }
                UserEvent::ExtensionsListed { list } => {
                    ext_state.installed = list;
                    refresh_internal_tabs(&mut tabs, &data, &ext_state);
                    sync_ui(&chrome_webview, &tabs, active_tab_id, &data, &ext_state);
                }
                UserEvent::ExtensionStatus { message, is_error } => {
                    ext_state.status_msg = Some(message);
                    ext_state.status_is_error = is_error;
                    request_extension_list(&chrome_webview, proxy.clone());
                    refresh_internal_tabs(&mut tabs, &data, &ext_state);
                    sync_ui(&chrome_webview, &tabs, active_tab_id, &data, &ext_state);
                }
                UserEvent::SyncFinished { result, silent } => {
                    let mut data_changed = false;
                    match result {
                        Ok(sync::SyncOutcome::Pulled(remote)) => {
                            let count = remote.bookmarks.len();
                            data.apply_sync_payload(remote);
                            data_changed = true;
                            ext_state.sync_msg = Some(format!(
                                "Đã đồng bộ từ Cloud ({count} dấu trang)."
                            ));
                            ext_state.sync_is_error = false;
                        }
                        Ok(sync::SyncOutcome::Pushed(ts)) => {
                            data.sync.updated_at = ts;
                            data.save();
                            ext_state.sync_msg =
                                Some("Đã đẩy dấu trang lên Cloud thành công!".to_string());
                            ext_state.sync_is_error = false;
                        }
                        Ok(sync::SyncOutcome::UpToDate) => {
                            ext_state.sync_msg =
                                Some("Dấu trang trên máy và Cloud đã đồng bộ mới nhất.".to_string());
                            ext_state.sync_is_error = false;
                        }
                        Err(err) => {
                            ext_state.sync_msg = Some(err);
                            ext_state.sync_is_error = true;
                        }
                    }
                    if data_changed || !silent {
                        refresh_internal_tabs(&mut tabs, &data, &ext_state);
                        sync_ui(&chrome_webview, &tabs, active_tab_id, &data, &ext_state);
                    }
                }
                UserEvent::Ipc(cmd) => match cmd {
                    IpcCommand::UiReady => {
                        sync_ui(&chrome_webview, &tabs, active_tab_id, &data, &ext_state);
                        if tabs
                            .iter()
                            .any(|t| t.id == active_tab_id && t.url == "rustchrome://newtab")
                        {
                            focus_omnibox(&chrome_webview);
                        }
                    }
                    IpcCommand::NewTab { url } => {
                        let target = url
                            .as_deref()
                            .map(normalize_input)
                            .unwrap_or_else(|| "rustchrome://newtab".to_string());
                        if let Ok(tab) = create_tab(
                            next_tab_id,
                            &target,
                            false,
                            &window,
                            proxy.clone(),
                            &data,
                            &ext_state,
                        ) {
                            active_tab_id = tab.id;
                            next_tab_id += 1;
                            tabs.push(tab);
                            update_tab_visibility(&tabs, active_tab_id);
                            window.set_title("Tab mới - RustChrome");
                            sync_ui(&chrome_webview, &tabs, active_tab_id, &data, &ext_state);
                            if target == "rustchrome://newtab" {
                                focus_omnibox(&chrome_webview);
                            }
                        }
                    }
                    IpcCommand::NewIncognitoTab { url } => {
                        let target = url
                            .as_deref()
                            .map(normalize_input)
                            .unwrap_or_else(|| "rustchrome://newtab".to_string());
                        if let Ok(tab) = create_tab(
                            next_tab_id,
                            &target,
                            true,
                            &window,
                            proxy.clone(),
                            &data,
                            &ext_state,
                        ) {
                            active_tab_id = tab.id;
                            next_tab_id += 1;
                            tabs.push(tab);
                            update_tab_visibility(&tabs, active_tab_id);
                            window.set_title("Tab ẩn danh - RustChrome");
                            sync_ui(&chrome_webview, &tabs, active_tab_id, &data, &ext_state);
                            if target == "rustchrome://newtab" {
                                focus_omnibox(&chrome_webview);
                            }
                        }
                    }
                    IpcCommand::SwitchTab { id } => {
                        if let Some(tab) = tabs.iter().find(|t| t.id == id) {
                            active_tab_id = id;
                            window.set_title(&format!("{} - RustChrome", tab.title));
                            update_tab_visibility(&tabs, active_tab_id);
                            sync_ui(&chrome_webview, &tabs, active_tab_id, &data, &ext_state);
                        }
                    }
                    IpcCommand::CloseTab { id } => {
                        if tabs.len() <= 1 {
                            data.save();
                            *control_flow = ControlFlow::Exit;
                            return;
                        }
                        if let Some(idx) = tabs.iter().position(|t| t.id == id) {
                            let removed = tabs.remove(idx);
                            let _ = removed.webview.set_visible(false);
                            drop(removed);
                            if active_tab_id == id {
                                let new_idx = idx.min(tabs.len() - 1);
                                active_tab_id = tabs[new_idx].id;
                                window.set_title(&format!("{} - RustChrome", tabs[new_idx].title));
                            }
                            update_tab_visibility(&tabs, active_tab_id);
                            sync_ui(&chrome_webview, &tabs, active_tab_id, &data, &ext_state);
                        }
                    }
                    IpcCommand::CloseActiveTab => {
                        let _ = proxy.send_event(UserEvent::Ipc(IpcCommand::CloseTab {
                            id: active_tab_id,
                        }));
                    }
                    IpcCommand::Navigate { input } | IpcCommand::ContentNavigate { input } => {
                        let is_incog = tabs
                            .iter()
                            .find(|t| t.id == active_tab_id)
                            .map(|t| t.incognito)
                            .unwrap_or(false);
                        if !is_incog {
                            data.add_search_history(&input);
                        }
                        if open_folder.as_deref() == Some("__omnibox__") {
                            open_folder = None;
                            folder_popup_wv = None;
                            omnibox_suggestions.clear();
                            omnibox_selected = None;
                            let _ = chrome_webview.evaluate_script(
                                "window.__setOpenFolder && window.__setOpenFolder(null);",
                            );
                        }
                        let target = normalize_input(&input);
                        if let Some(tab) = tabs.iter_mut().find(|t| t.id == active_tab_id) {
                            load_in_tab(tab, &target, &data, &ext_state);
                        }
                        sync_ui(&chrome_webview, &tabs, active_tab_id, &data, &ext_state);
                        if target == "rustchrome://newtab" {
                            focus_omnibox(&chrome_webview);
                        }
                    }
                    IpcCommand::OpenInternal { page } => {
                        if page == "rustchrome://extensions" {
                            request_extension_list(&chrome_webview, proxy.clone());
                        }
                        if let Some(tab) = tabs.iter_mut().find(|t| t.id == active_tab_id) {
                            load_in_tab(tab, &page, &data, &ext_state);
                            window.set_title(&format!("{} - RustChrome", tab.title));
                        }
                        sync_ui(&chrome_webview, &tabs, active_tab_id, &data, &ext_state);
                    }
                    IpcCommand::Back => {
                        if let Some(tab) = tabs.iter().find(|t| t.id == active_tab_id) {
                            let _ = tab.webview.evaluate_script("history.back()");
                        }
                    }
                    IpcCommand::Forward => {
                        if let Some(tab) = tabs.iter().find(|t| t.id == active_tab_id) {
                            let _ = tab.webview.evaluate_script("history.forward()");
                        }
                    }
                    IpcCommand::Reload => {
                        if let Some(tab) = tabs.iter_mut().find(|t| t.id == active_tab_id) {
                            if tab.url.starts_with("rustchrome://") {
                                let url = tab.url.clone();
                                load_in_tab(tab, &url, &data, &ext_state);
                            } else {
                                let _ = tab.webview.evaluate_script("location.reload()");
                            }
                        }
                    }
                    IpcCommand::ToggleBookmark => {
                        if let Some(tab) = tabs.iter().find(|t| t.id == active_tab_id) {
                            data.toggle_bookmark(tab.title.clone(), tab.url.clone());
                            refresh_internal_tabs(&mut tabs, &data, &ext_state);
                            sync_ui(&chrome_webview, &tabs, active_tab_id, &data, &ext_state);
                            trigger_auto_push(&data, proxy.clone());
                        }
                    }
                    IpcCommand::RemoveBookmark { url } => {
                        data.remove_bookmark(&url);
                        if let (Some(ref fname), Some(ref popup)) = (&open_folder, &folder_popup_wv) {
                            let items: Vec<&Bookmark> = data
                                .bookmarks
                                .iter()
                                .filter(|b| b.folder.as_deref() == Some(fname.as_str()))
                                .collect();
                            let payload = serde_json::json!({
                                "folder": fname,
                                "dark_mode": data.dark_mode,
                                "items": items,
                            });
                            let _ = popup.evaluate_script(&format!(
                                "window.__renderFolder && window.__renderFolder({payload});"
                            ));
                        }
                        refresh_internal_tabs(&mut tabs, &data, &ext_state);
                        sync_ui(&chrome_webview, &tabs, active_tab_id, &data, &ext_state);
                        trigger_auto_push(&data, proxy.clone());
                    }
                    IpcCommand::ClearHistory => {
                        data.clear_history();
                        refresh_internal_tabs(&mut tabs, &data, &ext_state);
                        sync_ui(&chrome_webview, &tabs, active_tab_id, &data, &ext_state);
                    }
                    IpcCommand::ZoomDelta { delta } => {
                        if let Some(tab) = tabs.iter_mut().find(|t| t.id == active_tab_id) {
                            tab.zoom = (tab.zoom + delta).clamp(0.5, 2.5);
                            let _ = tab.webview.zoom(tab.zoom);
                        }
                        sync_ui(&chrome_webview, &tabs, active_tab_id, &data, &ext_state);
                    }
                    IpcCommand::ZoomReset => {
                        if let Some(tab) = tabs.iter_mut().find(|t| t.id == active_tab_id) {
                            tab.zoom = 1.0;
                            let _ = tab.webview.zoom(1.0);
                        }
                        sync_ui(&chrome_webview, &tabs, active_tab_id, &data, &ext_state);
                    }
                    IpcCommand::ToggleTheme => {
                        data.dark_mode = !data.dark_mode;
                        data.save();
                        refresh_internal_tabs(&mut tabs, &data, &ext_state);
                        sync_ui(&chrome_webview, &tabs, active_tab_id, &data, &ext_state);
                    }
                    IpcCommand::ToggleDevtools => {
                        if let Some(tab) = tabs.iter().find(|t| t.id == active_tab_id) {
                            if tab.webview.is_devtools_open() {
                                tab.webview.close_devtools();
                            } else {
                                tab.webview.open_devtools();
                            }
                        }
                    }
                    IpcCommand::FocusOmnibox => {
                        focus_omnibox(&chrome_webview);
                    }
                    IpcCommand::InstallExtensionFromUrl { input } => {
                        if ext_state.installing {
                            return;
                        }
                        match extract_cws_extension_id(&input) {
                            Some(ext_id) => {
                                ext_state.installing = true;
                                ext_state.status_msg = Some(format!(
                                    "Đang tải và giải nén tiện ích ({ext_id}) từ Chrome Web Store..."
                                ));
                                ext_state.status_is_error = false;

                                // Open rustchrome://extensions in a new tab if not already on it
                                let on_ext_page = tabs
                                    .iter()
                                    .find(|t| t.id == active_tab_id)
                                    .map(|t| t.url == "rustchrome://extensions")
                                    .unwrap_or(false);
                                if !on_ext_page {
                                    if let Ok(tab) = create_tab(
                                        next_tab_id,
                                        "rustchrome://extensions",
                                        false,
                                        &window,
                                        proxy.clone(),
                                        &data,
                                        &ext_state,
                                    ) {
                                        active_tab_id = tab.id;
                                        next_tab_id += 1;
                                        tabs.push(tab);
                                        update_tab_visibility(&tabs, active_tab_id);
                                        window.set_title("Tiện ích mở rộng - RustChrome");
                                    }
                                } else {
                                    refresh_internal_tabs(&mut tabs, &data, &ext_state);
                                }

                                sync_ui(&chrome_webview, &tabs, active_tab_id, &data, &ext_state);

                                let dl_proxy = proxy.clone();
                                std::thread::spawn(move || {
                                    let res = extensions::download_and_extract_crx(&ext_id);
                                    let _ = dl_proxy
                                        .send_event(UserEvent::ExtensionExtracted { result: res });
                                });
                            }
                            None => {
                                ext_state.status_msg = Some(
                                    "Link hoặc ID không hợp lệ. Hãy dán link từ chromewebstore.google.com hoặc ID 32 ký tự."
                                        .to_string(),
                                );
                                ext_state.status_is_error = true;
                                refresh_internal_tabs(&mut tabs, &data, &ext_state);
                                sync_ui(&chrome_webview, &tabs, active_tab_id, &data, &ext_state);
                            }
                        }
                    }
                    IpcCommand::InstallUnpackedExtension => {
                        if let Some(folder) = rfd::FileDialog::new()
                            .set_title("Chọn thư mục Extension (chứa manifest.json)")
                            .pick_folder()
                        {
                            if !folder.join("manifest.json").exists() {
                                ext_state.status_msg = Some(
                                    "Thư mục đã chọn không chứa file manifest.json.".to_string(),
                                );
                                ext_state.status_is_error = true;
                                refresh_internal_tabs(&mut tabs, &data, &ext_state);
                                sync_ui(&chrome_webview, &tabs, active_tab_id, &data, &ext_state);
                            } else {
                                ext_state.installing = true;
                                ext_state.status_msg = Some("Đang nạp tiện ích...".to_string());
                                ext_state.status_is_error = false;
                                refresh_internal_tabs(&mut tabs, &data, &ext_state);
                                sync_ui(&chrome_webview, &tabs, active_tab_id, &data, &ext_state);

                                #[cfg(target_os = "windows")]
                                {
                                    let add_proxy = proxy.clone();
                                    extensions::add_extension(&chrome_webview, &folder, move |res| {
                                        let _ = add_proxy
                                            .send_event(UserEvent::ExtensionAdded { result: res });
                                    });
                                }
                            }
                        }
                    }
                    IpcCommand::ToggleExtension { id, enabled } => {
                        #[cfg(target_os = "windows")]
                        {
                            let t_proxy = proxy.clone();
                            extensions::set_extension_enabled(
                                &chrome_webview,
                                id,
                                enabled,
                                move |res| {
                                    let (msg, is_err) = match res {
                                        Ok(()) => (
                                            if enabled {
                                                "Đã bật tiện ích.".to_string()
                                            } else {
                                                "Đã tắt tiện ích.".to_string()
                                            },
                                            false,
                                        ),
                                        Err(e) => (format!("Lỗi thay đổi trạng thái: {e}"), true),
                                    };
                                    let _ = t_proxy.send_event(UserEvent::ExtensionStatus {
                                        message: msg,
                                        is_error: is_err,
                                    });
                                },
                            );
                        }
                    }
                    IpcCommand::RemoveExtension { id } => {
                        #[cfg(target_os = "windows")]
                        {
                            let r_proxy = proxy.clone();
                            let id_clone = id.clone();
                            extensions::remove_extension(&chrome_webview, id, move |res| {
                                let ext_dir = extensions::extensions_root_dir().join(&id_clone);
                                if ext_dir.exists() {
                                    let _ = std::fs::remove_dir_all(&ext_dir);
                                }
                                let (msg, is_err) = match res {
                                    Ok(()) => ("Đã xóa tiện ích.".to_string(), false),
                                    Err(e) => (format!("Lỗi khi xóa tiện ích: {e}"), true),
                                };
                                let _ = r_proxy.send_event(UserEvent::ExtensionStatus {
                                    message: msg,
                                    is_error: is_err,
                                });
                            });
                        }
                    }
                    IpcCommand::WindowDrag => {
                        let _ = window.drag_window();
                    }
                    IpcCommand::WindowMinimize => {
                        window.set_minimized(true);
                    }
                    IpcCommand::WindowToggleMaximize => {
                        window.set_maximized(!window.is_maximized());
                    }
                    IpcCommand::WindowClose => {
                        data.save();
                        *control_flow = ControlFlow::Exit;
                    }
                    IpcCommand::ImportBookmarksHtml => {
                        if let Some(path) = rfd::FileDialog::new()
                            .set_title("Chọn file dấu trang HTML xuất từ Chrome")
                            .add_filter("Chrome Bookmarks HTML", &["html", "htm"])
                            .pick_file()
                        {
                            if let Ok(html) = std::fs::read_to_string(&path) {
                                data.import_bookmarks_html(&html);
                            }
                            refresh_internal_tabs(&mut tabs, &data, &ext_state);
                            sync_ui(&chrome_webview, &tabs, active_tab_id, &data, &ext_state);
                        }
                    }
                    IpcCommand::ExportBookmarksHtml => {
                        if let Some(path) = rfd::FileDialog::new()
                            .set_title("Lưu file dấu trang HTML")
                            .set_file_name("rustchrome_bookmarks.html")
                            .add_filter("HTML", &["html"])
                            .save_file()
                        {
                            let html = data.export_bookmarks_html();
                            let _ = std::fs::write(&path, html);
                        }
                    }
                    IpcCommand::CreateFolder { name, move_url } => {
                        if let Some(created) = data.create_folder(&name) {
                            if let Some(url) = move_url {
                                data.move_bookmark_to_folder(&url, Some(created));
                            }
                            refresh_internal_tabs(&mut tabs, &data, &ext_state);
                            sync_ui(&chrome_webview, &tabs, active_tab_id, &data, &ext_state);
                            trigger_auto_push(&data, proxy.clone());
                        }
                    }
                    IpcCommand::DeleteFolder { name } => {
                        if open_folder.as_deref() == Some(name.as_str()) {
                            open_folder = None;
                            folder_popup_wv = None;
                            let _ = chrome_webview.evaluate_script(
                                "window.__setOpenFolder && window.__setOpenFolder(null);",
                            );
                        }
                        data.delete_folder(&name);
                        refresh_internal_tabs(&mut tabs, &data, &ext_state);
                        sync_ui(&chrome_webview, &tabs, active_tab_id, &data, &ext_state);
                        trigger_auto_push(&data, proxy.clone());
                    }
                    IpcCommand::MoveBookmarkToFolder { url, folder } => {
                        data.move_bookmark_to_folder(&url, folder);
                        if let (Some(ref fname), Some(ref popup)) = (&open_folder, &folder_popup_wv) {
                            let items: Vec<&Bookmark> = data
                                .bookmarks
                                .iter()
                                .filter(|b| b.folder.as_deref() == Some(fname.as_str()))
                                .collect();
                            let payload = serde_json::json!({
                                "folder": fname,
                                "dark_mode": data.dark_mode,
                                "items": items,
                            });
                            let _ = popup.evaluate_script(&format!(
                                "window.__renderFolder && window.__renderFolder({payload});"
                            ));
                        }
                        refresh_internal_tabs(&mut tabs, &data, &ext_state);
                        sync_ui(&chrome_webview, &tabs, active_tab_id, &data, &ext_state);
                        trigger_auto_push(&data, proxy.clone());
                    }
                    IpcCommand::ReorderBookmark {
                        from_url,
                        to_url,
                        after,
                    } => {
                        data.reorder_bookmark(&from_url, &to_url, after);
                        refresh_internal_tabs(&mut tabs, &data, &ext_state);
                        sync_ui(&chrome_webview, &tabs, active_tab_id, &data, &ext_state);
                    }
                    IpcCommand::ReorderFolder {
                        from_folder,
                        to_folder,
                        after,
                    } => {
                        data.reorder_folder(&from_folder, &to_folder, after);
                        refresh_internal_tabs(&mut tabs, &data, &ext_state);
                        sync_ui(&chrome_webview, &tabs, active_tab_id, &data, &ext_state);
                    }
                    IpcCommand::ReorderBarItem {
                        from_key,
                        to_key,
                        after,
                    } => {
                        data.reorder_bar_item(&from_key, &to_key, after);
                        sync_ui(&chrome_webview, &tabs, active_tab_id, &data, &ext_state);
                        trigger_auto_push(&data, proxy.clone());
                    }
                    IpcCommand::SaveSyncConfig {
                        url,
                        secret,
                        auto_sync,
                    } => {
                        data.sync.url = url.trim().to_string();
                        data.sync.secret = secret.trim().to_string();
                        data.sync.auto_sync = auto_sync;
                        data.save();
                        ext_state.sync_msg = Some("Đã lưu cấu hình đồng bộ Cloud.".to_string());
                        ext_state.sync_is_error = false;
                        refresh_internal_tabs(&mut tabs, &data, &ext_state);
                    }
                    IpcCommand::SyncNow => {
                        let sync_url = data.sync.url.clone();
                        let sync_secret = data.sync.secret.clone();
                        let local_payload = data.to_sync_payload();
                        ext_state.sync_msg = Some("Đang đồng bộ 2 chiều với Cloud...".to_string());
                        ext_state.sync_is_error = false;
                        refresh_internal_tabs(&mut tabs, &data, &ext_state);
                        let sync_proxy = proxy.clone();
                        std::thread::spawn(move || {
                            let res = sync::sync_two_way(&sync_url, &sync_secret, local_payload);
                            let _ = sync_proxy.send_event(UserEvent::SyncFinished {
                                result: res,
                                silent: false,
                            });
                        });
                    }
                    IpcCommand::SyncForcePush => {
                        let sync_url = data.sync.url.clone();
                        let sync_secret = data.sync.secret.clone();
                        data.touch_bookmarks_updated();
                        data.save();
                        let local_payload = data.to_sync_payload();
                        ext_state.sync_msg = Some("Đang đẩy dấu trang lên Cloud...".to_string());
                        ext_state.sync_is_error = false;
                        refresh_internal_tabs(&mut tabs, &data, &ext_state);
                        let sync_proxy = proxy.clone();
                        std::thread::spawn(move || {
                            let res = sync::push_bookmarks(&sync_url, &sync_secret, &local_payload)
                                .map(sync::SyncOutcome::Pushed);
                            let _ = sync_proxy.send_event(UserEvent::SyncFinished {
                                result: res,
                                silent: false,
                            });
                        });
                    }
                    IpcCommand::SyncForcePull => {
                        let sync_url = data.sync.url.clone();
                        let sync_secret = data.sync.secret.clone();
                        ext_state.sync_msg = Some("Đang tải dấu trang từ Cloud...".to_string());
                        ext_state.sync_is_error = false;
                        refresh_internal_tabs(&mut tabs, &data, &ext_state);
                        let sync_proxy = proxy.clone();
                        std::thread::spawn(move || {
                            let res = match sync::pull_bookmarks(&sync_url, &sync_secret) {
                                Ok(Some(remote)) => Ok(sync::SyncOutcome::Pulled(remote)),
                                Ok(None) => Err("Cloud hiện chưa có dữ liệu dấu trang nào.".to_string()),
                                Err(e) => Err(e),
                            };
                            let _ = sync_proxy.send_event(UserEvent::SyncFinished {
                                result: res,
                                silent: false,
                            });
                        });
                    }
                    IpcCommand::OpenFolderMenu { folder, x } => {
                        if open_folder.as_deref() == Some(folder.as_str()) {
                            open_folder = None;
                            folder_popup_wv = None;
                            let _ = chrome_webview.evaluate_script(
                                "window.__setOpenFolder && window.__setOpenFolder(null);",
                            );
                            return;
                        }

                        // Close any previous popup first
                        folder_popup_wv = None;

                        let items: Vec<&Bookmark> = data
                            .bookmarks
                            .iter()
                            .filter(|b| b.folder.as_deref() == Some(folder.as_str()))
                            .collect();

                        let scale = window.scale_factor();
                        let win_size = window.inner_size().to_logical::<f64>(scale);

                        let popup_w = 290.0_f64;
                        let body_h = if items.is_empty() {
                            104.0
                        } else {
                            ((items.len() as f64) * 42.0 + 18.0).min(296.0)
                        };
                        let max_h = (win_size.height - CHROME_BAR_HEIGHT as f64 - 16.0).max(180.0);
                        let popup_h = (42.0 + body_h + 80.0).min(max_h);

                        let clamped_x = x
                            .unwrap_or_else(|| (win_size.width - popup_w - 8.0).max(6.0))
                            .clamp(6.0, (win_size.width - popup_w - 6.0).max(6.0));

                        let bounds = Rect {
                            position: LogicalPosition::new(clamped_x, CHROME_BAR_HEIGHT as f64)
                                .into(),
                            size: LogicalSize::new(popup_w, popup_h).into(),
                        };

                        let html = folder_popup::folder_popup_html(&folder, &items, data.dark_mode);
                        let popup_proxy = proxy.clone();
                        let mut popup_builder = WebViewBuilder::new()
                            .with_bounds(bounds)
                            .with_html(html)
                            .with_ipc_handler(move |req| {
                                if let Ok(cmd) = serde_json::from_str::<IpcCommand>(req.body()) {
                                    let _ = popup_proxy.send_event(UserEvent::Ipc(cmd));
                                }
                            });
                        #[cfg(target_os = "windows")]
                        {
                            popup_builder = popup_builder.with_browser_extensions_enabled(true);
                        }
                        if let Ok(wv) = popup_builder.build_as_child(&window) {
                            let _ = wv.focus();
                            folder_popup_wv = Some(wv);
                            open_folder = Some(folder.clone());
                            if let Ok(fjson) = serde_json::to_string(&folder) {
                                let _ = chrome_webview.evaluate_script(&format!(
                                    "window.__setOpenFolder && window.__setOpenFolder({fjson});"
                                ));
                            }
                        }
                    }
                    IpcCommand::OpenOverflowMenu { keys, x } => {
                        if open_folder.as_deref() == Some("__overflow__") {
                            open_folder = None;
                            folder_popup_wv = None;
                            let _ = chrome_webview.evaluate_script(
                                "window.__setOpenFolder && window.__setOpenFolder(null);",
                            );
                            return;
                        }

                        folder_popup_wv = None;

                        let mut items: Vec<folder_popup::OverflowItem> = Vec::new();
                        for key in &keys {
                            if let Some(fname) = key.strip_prefix("f:") {
                                if data.bookmark_folders.iter().any(|f| f == fname) {
                                    let count = data
                                        .bookmarks
                                        .iter()
                                        .filter(|b| b.folder.as_deref() == Some(fname))
                                        .count();
                                    items.push(folder_popup::OverflowItem::Folder {
                                        name: fname.to_string(),
                                        count,
                                    });
                                }
                            } else if let Some(url) = key.strip_prefix("b:") {
                                if let Some(bm) = data
                                    .bookmarks
                                    .iter()
                                    .find(|b| b.folder.is_none() && b.url == url)
                                {
                                    items.push(folder_popup::OverflowItem::Bookmark {
                                        title: bm.title.clone(),
                                        url: bm.url.clone(),
                                    });
                                }
                            }
                        }

                        if items.is_empty() {
                            return;
                        }

                        let scale = window.scale_factor();
                        let win_size = window.inner_size().to_logical::<f64>(scale);
                        let popup_w = 300.0_f64;
                        let max_h = (win_size.height - CHROME_BAR_HEIGHT as f64 - 16.0).max(160.0);
                        let popup_h = ((items.len() as f64) * 36.0 + 16.0).min(380.0).min(max_h);

                        let right_edge = x.unwrap_or(win_size.width - 8.0);
                        let clamped_x = (right_edge - popup_w)
                            .clamp(6.0, (win_size.width - popup_w - 6.0).max(6.0));

                        let bounds = Rect {
                            position: LogicalPosition::new(clamped_x, CHROME_BAR_HEIGHT as f64)
                                .into(),
                            size: LogicalSize::new(popup_w, popup_h).into(),
                        };

                        let html = folder_popup::overflow_popup_html(&items, data.dark_mode);
                        let popup_proxy = proxy.clone();
                        let mut popup_builder = WebViewBuilder::new()
                            .with_bounds(bounds)
                            .with_html(html)
                            .with_ipc_handler(move |req| {
                                if let Ok(cmd) = serde_json::from_str::<IpcCommand>(req.body()) {
                                    let _ = popup_proxy.send_event(UserEvent::Ipc(cmd));
                                }
                            });
                        #[cfg(target_os = "windows")]
                        {
                            popup_builder = popup_builder.with_browser_extensions_enabled(true);
                        }
                        if let Ok(wv) = popup_builder.build_as_child(&window) {
                            let _ = wv.focus();
                            folder_popup_wv = Some(wv);
                            open_folder = Some("__overflow__".to_string());
                            let _ = chrome_webview.evaluate_script(
                                "window.__setOpenFolder && window.__setOpenFolder('__overflow__');",
                            );
                        }
                    }
                    IpcCommand::CloseFolderPopup => {
                        if open_folder.is_none() && folder_popup_wv.is_none() {
                            return;
                        }
                        open_folder = None;
                        folder_popup_wv = None;
                        omnibox_suggestions.clear();
                        omnibox_selected = None;
                        let _ = chrome_webview.evaluate_script(
                            "window.__setOpenFolder && window.__setOpenFolder(null);",
                        );
                    }
                    IpcCommand::OmniboxSuggest { query, x, w } => {
                        omnibox_last_query = query.clone();
                        omnibox_last_rect = (x, w);
                        omnibox_suggestions = build_omnibox_suggestions(&query, &data);
                        omnibox_selected = None;

                        if omnibox_suggestions.is_empty() {
                            if open_folder.as_deref() == Some("__omnibox__") {
                                open_folder = None;
                                folder_popup_wv = None;
                                let _ = chrome_webview.evaluate_script(
                                    "window.__setOpenFolder && window.__setOpenFolder(null);",
                                );
                            }
                            return;
                        }

                        let scale = window.scale_factor();
                        let win_size = window.inner_size().to_logical::<f64>(scale);
                        let popup_w = w.clamp(280.0, (win_size.width - 16.0).max(280.0));
                        let popup_h = ((omnibox_suggestions.len() as f64) * 40.0 + 14.0)
                            .min((win_size.height - 104.0).max(120.0));
                        let clamped_x = x.clamp(6.0, (win_size.width - popup_w - 6.0).max(6.0));
                        let bounds = Rect {
                            position: LogicalPosition::new(clamped_x, 86.0).into(),
                            size: LogicalSize::new(popup_w, popup_h).into(),
                        };

                        if open_folder.as_deref() == Some("__omnibox__") {
                            if let Some(ref wv) = folder_popup_wv {
                                let _ = wv.set_bounds(bounds);
                                let payload = serde_json::json!({
                                    "dark_mode": data.dark_mode,
                                    "items": omnibox_suggestions,
                                    "selected": serde_json::Value::Null,
                                });
                                let _ = wv.evaluate_script(&format!(
                                    "window.__renderSuggestions && window.__renderSuggestions({payload});"
                                ));
                                return;
                            }
                        }

                        folder_popup_wv = None;
                        let html = folder_popup::omnibox_suggest_popup_html(
                            &omnibox_suggestions,
                            data.dark_mode,
                        );
                        let popup_proxy = proxy.clone();
                        let mut popup_builder = WebViewBuilder::new()
                            .with_bounds(bounds)
                            .with_html(html)
                            .with_ipc_handler(move |req| {
                                if let Ok(cmd) = serde_json::from_str::<IpcCommand>(req.body()) {
                                    let _ = popup_proxy.send_event(UserEvent::Ipc(cmd));
                                }
                            });
                        #[cfg(target_os = "windows")]
                        {
                            popup_builder = popup_builder.with_browser_extensions_enabled(true);
                        }
                        if let Ok(wv) = popup_builder.build_as_child(&window) {
                            folder_popup_wv = Some(wv);
                            open_folder = Some("__omnibox__".to_string());
                            let _ = chrome_webview.evaluate_script(
                                "window.__setOpenFolder && window.__setOpenFolder('__omnibox__');",
                            );
                            // Keep keyboard focus inside the omnibox while typing
                            let _ = chrome_webview.focus();
                        }
                    }
                    IpcCommand::OmniboxMoveSelection { delta } => {
                        if omnibox_suggestions.is_empty()
                            || open_folder.as_deref() != Some("__omnibox__")
                        {
                            return;
                        }
                        let len = omnibox_suggestions.len() as i32;
                        let next = match omnibox_selected {
                            None => {
                                if delta > 0 { 0 } else { len - 1 }
                            }
                            Some(cur) => (cur as i32 + delta).rem_euclid(len),
                        } as usize;
                        omnibox_selected = Some(next);
                        if let Some(ref wv) = folder_popup_wv {
                            let _ = wv.evaluate_script(&format!(
                                "window.__setSelected && window.__setSelected({next});"
                            ));
                        }
                        if let Some(item) = omnibox_suggestions.get(next) {
                            if let Ok(vjson) = serde_json::to_string(&item.value) {
                                let _ = chrome_webview.evaluate_script(&format!(
                                    "window.__setOmniboxPreview && window.__setOmniboxPreview({vjson});"
                                ));
                            }
                        }
                    }
                    IpcCommand::OmniboxPick { value } => {
                        open_folder = None;
                        folder_popup_wv = None;
                        omnibox_suggestions.clear();
                        omnibox_selected = None;
                        let _ = chrome_webview.evaluate_script(
                            "window.__setOpenFolder && window.__setOpenFolder(null);",
                        );
                        let is_incog = tabs
                            .iter()
                            .find(|t| t.id == active_tab_id)
                            .map(|t| t.incognito)
                            .unwrap_or(false);
                        if !is_incog {
                            data.add_search_history(&value);
                        }
                        let target = normalize_input(&value);
                        if let Some(tab) = tabs.iter_mut().find(|t| t.id == active_tab_id) {
                            load_in_tab(tab, &target, &data, &ext_state);
                        }
                        sync_ui(&chrome_webview, &tabs, active_tab_id, &data, &ext_state);
                    }
                    IpcCommand::RemoveSearchHistory { query } => {
                        data.remove_search_history(&query);
                        let (x, w) = omnibox_last_rect;
                        let _ = proxy.send_event(UserEvent::Ipc(IpcCommand::OmniboxSuggest {
                            query: omnibox_last_query.clone(),
                            x,
                            w,
                        }));
                    }
                    IpcCommand::SpaUrlChanged { url } => {
                        if url.starts_with("http://") || url.starts_with("https://") {
                            if let Some(tab) = tabs.iter_mut().find(|t| t.id == active_tab_id) {
                                if tab.url != url {
                                    tab.url = url.clone();
                                    if !tab.incognito {
                                        data.add_history(tab.title.clone(), url);
                                    }
                                    sync_ui(&chrome_webview, &tabs, active_tab_id, &data, &ext_state);
                                }
                            }
                        }
                    }
                    IpcCommand::FolderOpenUrl { url, new_tab } => {
                        open_folder = None;
                        folder_popup_wv = None;
                        let _ = chrome_webview.evaluate_script(
                            "window.__setOpenFolder && window.__setOpenFolder(null);",
                        );
                        let act = if new_tab {
                            context_menu::ContextMenuAction::OpenUrlNewTab(url)
                        } else {
                            context_menu::ContextMenuAction::OpenUrl(url)
                        };
                        handle_menu_action(
                            act,
                            &window,
                            &chrome_webview,
                            &mut tabs,
                            &mut active_tab_id,
                            &mut next_tab_id,
                            &mut data,
                            &mut ext_state,
                            proxy.clone(),
                        );
                    }
                    IpcCommand::FolderAddCurrent { folder } => {
                        open_folder = None;
                        folder_popup_wv = None;
                        let _ = chrome_webview.evaluate_script(
                            "window.__setOpenFolder && window.__setOpenFolder(null);",
                        );
                        handle_menu_action(
                            context_menu::ContextMenuAction::AddCurrentToFolder(Some(folder)),
                            &window,
                            &chrome_webview,
                            &mut tabs,
                            &mut active_tab_id,
                            &mut next_tab_id,
                            &mut data,
                            &mut ext_state,
                            proxy.clone(),
                        );
                    }
                    IpcCommand::AddCurrentToFolder { folder } => {
                        open_folder = None;
                        folder_popup_wv = None;
                        let _ = chrome_webview.evaluate_script(
                            "window.__setOpenFolder && window.__setOpenFolder(null);",
                        );
                        handle_menu_action(
                            context_menu::ContextMenuAction::AddCurrentToFolder(folder),
                            &window,
                            &chrome_webview,
                            &mut tabs,
                            &mut active_tab_id,
                            &mut next_tab_id,
                            &mut data,
                            &mut ext_state,
                            proxy.clone(),
                        );
                    }
                    IpcCommand::PromptNewFolder { move_url } => {
                        open_folder = None;
                        folder_popup_wv = None;
                        let _ = chrome_webview.evaluate_script(
                            "window.__setOpenFolder && window.__setOpenFolder(null);",
                        );
                        handle_menu_action(
                            context_menu::ContextMenuAction::PromptNewFolder { move_url },
                            &window,
                            &chrome_webview,
                            &mut tabs,
                            &mut active_tab_id,
                            &mut next_tab_id,
                            &mut data,
                            &mut ext_state,
                            proxy.clone(),
                        );
                    }
                    IpcCommand::FolderContextMenu { folder, x } => {
                        folder_popup_wv = None;
                        let scale = window.scale_factor();
                        let win_size = window.inner_size().to_logical::<f64>(scale);
                        let popup_w = 264.0_f64;
                        let popup_h = 128.0_f64;
                        let clamped_x = x
                            .unwrap_or(12.0)
                            .clamp(6.0, (win_size.width - popup_w - 6.0).max(6.0));
                        let bounds = Rect {
                            position: LogicalPosition::new(clamped_x, CHROME_BAR_HEIGHT as f64)
                                .into(),
                            size: LogicalSize::new(popup_w, popup_h).into(),
                        };
                        let html = folder_popup::context_menu_popup_html(
                            &folder_popup::ContextMenuKind::Folder { folder },
                            data.dark_mode,
                        );
                        let popup_proxy = proxy.clone();
                        let mut popup_builder = WebViewBuilder::new()
                            .with_bounds(bounds)
                            .with_html(html)
                            .with_ipc_handler(move |req| {
                                if let Ok(cmd) = serde_json::from_str::<IpcCommand>(req.body()) {
                                    let _ = popup_proxy.send_event(UserEvent::Ipc(cmd));
                                }
                            });
                        #[cfg(target_os = "windows")]
                        {
                            popup_builder = popup_builder.with_browser_extensions_enabled(true);
                        }
                        if let Ok(wv) = popup_builder.build_as_child(&window) {
                            let _ = wv.focus();
                            folder_popup_wv = Some(wv);
                            open_folder = Some("__ctx__".to_string());
                            let _ = chrome_webview.evaluate_script(
                                "window.__setOpenFolder && window.__setOpenFolder('__ctx__');",
                            );
                        }
                    }
                    IpcCommand::BookmarkContextMenu { url, x } => {
                        folder_popup_wv = None;
                        let scale = window.scale_factor();
                        let win_size = window.inner_size().to_logical::<f64>(scale);
                        let popup_w = 264.0_f64;
                        let folder_h = ((data.bookmark_folders.len() as f64) * 34.0).min(165.0);
                        let max_h = (win_size.height - CHROME_BAR_HEIGHT as f64 - 16.0).max(160.0);
                        let popup_h = (158.0 + folder_h).min(max_h);
                        let clamped_x = x
                            .unwrap_or(12.0)
                            .clamp(6.0, (win_size.width - popup_w - 6.0).max(6.0));
                        let bounds = Rect {
                            position: LogicalPosition::new(clamped_x, CHROME_BAR_HEIGHT as f64)
                                .into(),
                            size: LogicalSize::new(popup_w, popup_h).into(),
                        };
                        let html = folder_popup::context_menu_popup_html(
                            &folder_popup::ContextMenuKind::Bookmark {
                                url,
                                folders: data.bookmark_folders.clone(),
                            },
                            data.dark_mode,
                        );
                        let popup_proxy = proxy.clone();
                        let mut popup_builder = WebViewBuilder::new()
                            .with_bounds(bounds)
                            .with_html(html)
                            .with_ipc_handler(move |req| {
                                if let Ok(cmd) = serde_json::from_str::<IpcCommand>(req.body()) {
                                    let _ = popup_proxy.send_event(UserEvent::Ipc(cmd));
                                }
                            });
                        #[cfg(target_os = "windows")]
                        {
                            popup_builder = popup_builder.with_browser_extensions_enabled(true);
                        }
                        if let Ok(wv) = popup_builder.build_as_child(&window) {
                            let _ = wv.focus();
                            folder_popup_wv = Some(wv);
                            open_folder = Some("__ctx__".to_string());
                            let _ = chrome_webview.evaluate_script(
                                "window.__setOpenFolder && window.__setOpenFolder('__ctx__');",
                            );
                        }
                    }
                    IpcCommand::BarContextMenu { x } => {
                        folder_popup_wv = None;
                        let scale = window.scale_factor();
                        let win_size = window.inner_size().to_logical::<f64>(scale);
                        let popup_w = 278.0_f64;
                        let has_folders = !data.bookmark_folders.is_empty();
                        let folder_h = if has_folders {
                            32.0 + ((data.bookmark_folders.len() as f64) * 34.0).min(165.0)
                        } else {
                            0.0
                        };
                        let max_h = (win_size.height - CHROME_BAR_HEIGHT as f64 - 16.0).max(160.0);
                        let popup_h = (128.0 + folder_h).min(max_h);
                        let clamped_x = x
                            .unwrap_or(12.0)
                            .clamp(6.0, (win_size.width - popup_w - 6.0).max(6.0));
                        let bounds = Rect {
                            position: LogicalPosition::new(clamped_x, CHROME_BAR_HEIGHT as f64)
                                .into(),
                            size: LogicalSize::new(popup_w, popup_h).into(),
                        };
                        let html = folder_popup::context_menu_popup_html(
                            &folder_popup::ContextMenuKind::Bar {
                                folders: data.bookmark_folders.clone(),
                            },
                            data.dark_mode,
                        );
                        let popup_proxy = proxy.clone();
                        let mut popup_builder = WebViewBuilder::new()
                            .with_bounds(bounds)
                            .with_html(html)
                            .with_ipc_handler(move |req| {
                                if let Ok(cmd) = serde_json::from_str::<IpcCommand>(req.body()) {
                                    let _ = popup_proxy.send_event(UserEvent::Ipc(cmd));
                                }
                            });
                        #[cfg(target_os = "windows")]
                        {
                            popup_builder = popup_builder.with_browser_extensions_enabled(true);
                        }
                        if let Ok(wv) = popup_builder.build_as_child(&window) {
                            let _ = wv.focus();
                            folder_popup_wv = Some(wv);
                            open_folder = Some("__ctx__".to_string());
                            let _ = chrome_webview.evaluate_script(
                                "window.__setOpenFolder && window.__setOpenFolder('__ctx__');",
                            );
                        }
                    }
                },
            },
            _ => {}
        }
    });
}
