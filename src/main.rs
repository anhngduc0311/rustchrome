#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod chrome_ui;
mod extensions;
mod google_sync;
mod icon;
mod pages;
mod storage;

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
    if (ctrl && key === 't') {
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
})();
"#;

#[derive(Debug, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
enum IpcCommand {
    UiReady,
    NewTab { url: Option<String> },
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
    SaveGoogleOauth { client_id: String, client_secret: String },
    GoogleSignIn,
    GoogleSyncNow,
    GoogleSignOut,
    ImportBookmarksHtml,
    ExportBookmarksHtml,
}

enum UserEvent {
    Ipc(IpcCommand),
    TabTitleChanged { tab_id: usize, title: String },
    TabPageLoad { tab_id: usize, event: PageLoadEvent, url: String },
    TabNewWindow { url: String },
    ExtensionExtracted { result: Result<PathBuf, String> },
    ExtensionAdded { result: Result<ExtensionInfo, String> },
    ExtensionsListed { list: Vec<ExtensionInfo> },
    ExtensionStatus { message: String, is_error: bool },
    GoogleSyncFinished { result: Result<google_sync::SyncResult, String> },
}

#[derive(Serialize)]
struct TabStateDto {
    id: usize,
    title: String,
    url: String,
    is_loading: bool,
    zoom: f64,
}

#[derive(Serialize)]
struct UiStateDto {
    tabs: Vec<TabStateDto>,
    active_tab_id: usize,
    is_bookmarked: bool,
    bookmarks: Vec<Bookmark>,
    dark_mode: bool,
    cws_extension_id: Option<String>,
    extension_installing: bool,
    extension_count: usize,
    google_signed_in: bool,
    google_name: String,
    google_email: String,
    google_picture: String,
}

struct Tab {
    id: usize,
    title: String,
    url: String,
    is_loading: bool,
    zoom: f64,
    webview: WebView,
}

struct ExtState {
    installed: Vec<ExtensionInfo>,
    installing: bool,
    status_msg: Option<String>,
    status_is_error: bool,
    google_syncing: bool,
    sync_status_msg: Option<String>,
    sync_status_is_error: bool,
}

impl Default for ExtState {
    fn default() -> Self {
        Self {
            installed: Vec::new(),
            installing: false,
            status_msg: None,
            status_is_error: false,
            google_syncing: false,
            sync_status_msg: None,
            sync_status_is_error: false,
        }
    }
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

fn create_tab(
    id: usize,
    initial_url: &str,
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
            let _ = new_win_proxy.send_event(UserEvent::TabNewWindow { url });
            false
        });

    #[cfg(target_os = "windows")]
    {
        builder = builder.with_browser_extensions_enabled(true);
    }

    let (title, url) = match initial_url {
        "rustchrome://newtab" => {
            builder = builder.with_html(pages::new_tab_html(&data.bookmarks, data.dark_mode));
            ("Tab mới".to_string(), "rustchrome://newtab".to_string())
        }
        "rustchrome://history" => {
            builder = builder.with_html(pages::history_html(&data.history, data.dark_mode));
            ("Lịch sử".to_string(), "rustchrome://history".to_string())
        }
        "rustchrome://bookmarks" => {
            builder = builder.with_html(pages::bookmarks_html(&data.bookmarks, data.dark_mode));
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
        "rustchrome://sync" => {
            builder = builder.with_html(pages::sync_html(
                &data.google,
                data.bookmarks.len(),
                ext_state.google_syncing,
                ext_state.sync_status_msg.as_deref(),
                ext_state.sync_status_is_error,
                data.dark_mode,
            ));
            (
                "Tài khoản & Đồng bộ Google".to_string(),
                "rustchrome://sync".to_string(),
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
        webview,
    })
}

fn load_in_tab(tab: &mut Tab, target: &str, data: &BrowserData, ext_state: &ExtState) {
    match target {
        "rustchrome://newtab" => {
            tab.url = "rustchrome://newtab".to_string();
            tab.title = "Tab mới".to_string();
            tab.is_loading = false;
            let _ = tab
                .webview
                .load_html(&pages::new_tab_html(&data.bookmarks, data.dark_mode));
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
            let _ = tab
                .webview
                .load_html(&pages::bookmarks_html(&data.bookmarks, data.dark_mode));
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
        "rustchrome://sync" => {
            tab.url = "rustchrome://sync".to_string();
            tab.title = "Tài khoản & Đồng bộ Google".to_string();
            tab.is_loading = false;
            let _ = tab.webview.load_html(&pages::sync_html(
                &data.google,
                data.bookmarks.len(),
                ext_state.google_syncing,
                ext_state.sync_status_msg.as_deref(),
                ext_state.sync_status_is_error,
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
            })
            .collect(),
        active_tab_id,
        is_bookmarked: data.is_bookmarked(active_url),
        bookmarks: data.bookmarks.clone(),
        dark_mode: data.dark_mode,
        cws_extension_id: extract_cws_extension_id(active_url),
        extension_installing: ext_state.installing,
        extension_count: ext_state.installed.len(),
        google_signed_in: data.google.is_signed_in(),
        google_name: data.google.user_name.clone(),
        google_email: data.google.user_email.clone(),
        google_picture: data.google.user_picture.clone(),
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

fn refresh_internal_tabs(tabs: &mut [Tab], data: &BrowserData, ext_state: &ExtState) {
    for tab in tabs.iter_mut() {
        if tab.url.starts_with("rustchrome://") {
            let url = tab.url.clone();
            load_in_tab(tab, &url, data, ext_state);
        }
    }
}

fn trigger_background_sync(
    data: &BrowserData,
    ext_state: &mut ExtState,
    proxy: EventLoopProxy<UserEvent>,
) {
    if !data.google.is_signed_in() || ext_state.google_syncing {
        return;
    }
    ext_state.google_syncing = true;
    let auth = data.google.clone();
    let bms = data.bookmarks.clone();
    let dark = data.dark_mode;
    std::thread::spawn(move || {
        let res = google_sync::sync_bookmarks_with_drive(auth, bms, dark);
        let _ = proxy.send_event(UserEvent::GoogleSyncFinished { result: res });
    });
}

fn request_extension_list(webview: &WebView, proxy: EventLoopProxy<UserEvent>) {
    #[cfg(target_os = "windows")]
    extensions::list_extensions(webview, move |list| {
        let _ = proxy.send_event(UserEvent::ExtensionsListed { list });
    });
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
    trigger_background_sync(&data, &mut ext_state, proxy.clone());

    // Initial tab
    let mut next_tab_id: usize = 1;
    let first_tab = create_tab(
        next_tab_id,
        "rustchrome://newtab",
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
                let _ = chrome_webview.set_bounds(chrome_bounds(&window));
                let c_bounds = content_bounds(&window);
                for tab in &tabs {
                    let _ = tab.webview.set_bounds(c_bounds);
                }
            }
            Event::UserEvent(user_event) => match user_event {
                UserEvent::TabTitleChanged { tab_id, title } => {
                    if let Some(tab) = tabs.iter_mut().find(|t| t.id == tab_id) {
                        if !title.trim().is_empty() {
                            tab.title = title.clone();
                            data.update_latest_history_title(&tab.url, &title);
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
                                    data.add_history(tab.title.clone(), url);
                                }
                            }
                        }
                    }
                    sync_ui(&chrome_webview, &tabs, active_tab_id, &data, &ext_state);
                }
                UserEvent::TabNewWindow { url } => {
                    let target = normalize_input(&url);
                    if let Ok(tab) = create_tab(
                        next_tab_id,
                        &target,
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
                UserEvent::GoogleSyncFinished { result } => {
                    ext_state.google_syncing = false;
                    match result {
                        Ok(sync_res) => {
                            data.google = sync_res.auth;
                            data.bookmarks = sync_res.merged_bookmarks;
                            data.save();
                            ext_state.sync_status_msg = Some(sync_res.message);
                            ext_state.sync_status_is_error = false;
                        }
                        Err(err) => {
                            ext_state.sync_status_msg = Some(err);
                            ext_state.sync_status_is_error = true;
                        }
                    }
                    refresh_internal_tabs(&mut tabs, &data, &ext_state);
                    sync_ui(&chrome_webview, &tabs, active_tab_id, &data, &ext_state);
                }
                UserEvent::Ipc(cmd) => match cmd {
                    IpcCommand::UiReady => {
                        sync_ui(&chrome_webview, &tabs, active_tab_id, &data, &ext_state);
                    }
                    IpcCommand::NewTab { url } => {
                        let target = url
                            .as_deref()
                            .map(normalize_input)
                            .unwrap_or_else(|| "rustchrome://newtab".to_string());
                        if let Ok(tab) = create_tab(
                            next_tab_id,
                            &target,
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
                        let target = normalize_input(&input);
                        if let Some(tab) = tabs.iter_mut().find(|t| t.id == active_tab_id) {
                            load_in_tab(tab, &target, &data, &ext_state);
                        }
                        sync_ui(&chrome_webview, &tabs, active_tab_id, &data, &ext_state);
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
                            trigger_background_sync(&data, &mut ext_state, proxy.clone());
                            refresh_internal_tabs(&mut tabs, &data, &ext_state);
                            sync_ui(&chrome_webview, &tabs, active_tab_id, &data, &ext_state);
                        }
                    }
                    IpcCommand::RemoveBookmark { url } => {
                        data.remove_bookmark(&url);
                        trigger_background_sync(&data, &mut ext_state, proxy.clone());
                        refresh_internal_tabs(&mut tabs, &data, &ext_state);
                        sync_ui(&chrome_webview, &tabs, active_tab_id, &data, &ext_state);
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
                        let _ = chrome_webview.focus();
                        let _ = chrome_webview
                            .evaluate_script("window.__focusOmnibox && window.__focusOmnibox();");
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
                    IpcCommand::SaveGoogleOauth {
                        client_id,
                        client_secret,
                    } => {
                        data.google.client_id = client_id;
                        data.google.client_secret = client_secret;
                        data.save();
                        ext_state.sync_status_msg = Some(
                            "Đã lưu cấu hình Google OAuth Client! Bây giờ bạn có thể nhấn Đăng nhập bằng Google."
                                .to_string(),
                        );
                        ext_state.sync_status_is_error = false;
                        refresh_internal_tabs(&mut tabs, &data, &ext_state);
                        sync_ui(&chrome_webview, &tabs, active_tab_id, &data, &ext_state);
                    }
                    IpcCommand::GoogleSignIn => {
                        if ext_state.google_syncing {
                            return;
                        }
                        if data.google.client_id.trim().is_empty() {
                            ext_state.sync_status_msg = Some(
                                "Vui lòng nhập và lưu Google OAuth Client ID trước khi đăng nhập."
                                    .to_string(),
                            );
                            ext_state.sync_status_is_error = true;
                            refresh_internal_tabs(&mut tabs, &data, &ext_state);
                            sync_ui(&chrome_webview, &tabs, active_tab_id, &data, &ext_state);
                            return;
                        }
                        ext_state.google_syncing = true;
                        ext_state.sync_status_msg = Some(
                            "Đã mở trang đăng nhập Google trên trình duyệt hệ thống. Vui lòng hoàn tất xác thực..."
                                .to_string(),
                        );
                        ext_state.sync_status_is_error = false;
                        refresh_internal_tabs(&mut tabs, &data, &ext_state);
                        sync_ui(&chrome_webview, &tabs, active_tab_id, &data, &ext_state);

                        let auth = data.google.clone();
                        let bms = data.bookmarks.clone();
                        let dark = data.dark_mode;
                        let s_proxy = proxy.clone();
                        std::thread::spawn(move || {
                            let res = google_sync::sign_in_and_sync(auth, bms, dark);
                            let _ = s_proxy.send_event(UserEvent::GoogleSyncFinished { result: res });
                        });
                    }
                    IpcCommand::GoogleSyncNow => {
                        if ext_state.google_syncing {
                            return;
                        }
                        ext_state.sync_status_msg =
                            Some("Đang đồng bộ dấu trang với Google Drive...".to_string());
                        ext_state.sync_status_is_error = false;
                        trigger_background_sync(&data, &mut ext_state, proxy.clone());
                        refresh_internal_tabs(&mut tabs, &data, &ext_state);
                        sync_ui(&chrome_webview, &tabs, active_tab_id, &data, &ext_state);
                    }
                    IpcCommand::GoogleSignOut => {
                        data.google.sign_out();
                        data.save();
                        ext_state.sync_status_msg =
                            Some("Đã đăng xuất khỏi tài khoản Google.".to_string());
                        ext_state.sync_status_is_error = false;
                        refresh_internal_tabs(&mut tabs, &data, &ext_state);
                        sync_ui(&chrome_webview, &tabs, active_tab_id, &data, &ext_state);
                    }
                    IpcCommand::ImportBookmarksHtml => {
                        if let Some(path) = rfd::FileDialog::new()
                            .set_title("Chọn file dấu trang HTML xuất từ Chrome")
                            .add_filter("Chrome Bookmarks HTML", &["html", "htm"])
                            .pick_file()
                        {
                            match std::fs::read_to_string(&path) {
                                Ok(html) => {
                                    let added = data.import_bookmarks_html(&html);
                                    ext_state.sync_status_msg = Some(format!(
                                        "Đã nhập thành công {added} dấu trang mới từ Chrome!"
                                    ));
                                    ext_state.sync_status_is_error = false;
                                    trigger_background_sync(&data, &mut ext_state, proxy.clone());
                                }
                                Err(e) => {
                                    ext_state.sync_status_msg =
                                        Some(format!("Không thể đọc file HTML: {e}"));
                                    ext_state.sync_status_is_error = true;
                                }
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
                            match std::fs::write(&path, html) {
                                Ok(()) => {
                                    ext_state.sync_status_msg = Some(format!(
                                        "Đã xuất {} dấu trang ra {}",
                                        data.bookmarks.len(),
                                        path.display()
                                    ));
                                    ext_state.sync_status_is_error = false;
                                }
                                Err(e) => {
                                    ext_state.sync_status_msg =
                                        Some(format!("Lỗi lưu file: {e}"));
                                    ext_state.sync_status_is_error = true;
                                }
                            }
                            refresh_internal_tabs(&mut tabs, &data, &ext_state);
                            sync_ui(&chrome_webview, &tabs, active_tab_id, &data, &ext_state);
                        }
                    }
                },
            },
            _ => {}
        }
    });
}
