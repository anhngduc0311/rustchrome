#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod chrome_ui;
mod pages;
mod storage;

use chrome_ui::{chrome_ui_html, CHROME_BAR_HEIGHT};
use serde::{Deserialize, Serialize};
use storage::{normalize_input, Bookmark, BrowserData};
use tao::{
    dpi::{LogicalPosition, LogicalSize},
    event::{Event, WindowEvent},
    event_loop::{ControlFlow, EventLoopBuilder, EventLoopProxy},
    window::{Window, WindowBuilder},
};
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
}

enum UserEvent {
    Ipc(IpcCommand),
    TabTitleChanged { tab_id: usize, title: String },
    TabPageLoad { tab_id: usize, event: PageLoadEvent, url: String },
    TabNewWindow { url: String },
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
}

struct Tab {
    id: usize,
    title: String,
    url: String,
    is_loading: bool,
    zoom: f64,
    webview: WebView,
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

fn load_in_tab(tab: &mut Tab, target: &str, data: &BrowserData) {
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
        url => {
            tab.url = url.to_string();
            tab.is_loading = true;
            let _ = tab.webview.load_url(url);
        }
    }
}

fn sync_ui(chrome_wv: &WebView, tabs: &[Tab], active_tab_id: usize, data: &BrowserData) {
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

fn refresh_internal_tabs(tabs: &mut [Tab], data: &BrowserData) {
    for tab in tabs.iter_mut() {
        if tab.url.starts_with("rustchrome://") {
            let url = tab.url.clone();
            load_in_tab(tab, &url, data);
        }
    }
}

fn main() -> wry::Result<()> {
    let event_loop = EventLoopBuilder::<UserEvent>::with_user_event().build();
    let proxy = event_loop.create_proxy();

    let window = WindowBuilder::new()
        .with_title("RustChrome")
        .with_inner_size(LogicalSize::new(1280.0, 820.0))
        .with_min_inner_size(LogicalSize::new(640.0, 480.0))
        .build(&event_loop)
        .expect("Failed to create browser window");

    let mut data = BrowserData::load();

    // Top Chrome Shell WebView
    let ui_proxy = proxy.clone();
    let chrome_webview = WebViewBuilder::new()
        .with_bounds(chrome_bounds(&window))
        .with_html(chrome_ui_html())
        .with_initialization_script(SHORTCUTS_SCRIPT)
        .with_ipc_handler(move |req| {
            if let Ok(cmd) = serde_json::from_str::<IpcCommand>(req.body()) {
                let _ = ui_proxy.send_event(UserEvent::Ipc(cmd));
            }
        })
        .build_as_child(&window)?;

    // Initial tab
    let mut next_tab_id: usize = 1;
    let first_tab = create_tab(
        next_tab_id,
        "rustchrome://newtab",
        &window,
        proxy.clone(),
        &data,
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
                    sync_ui(&chrome_webview, &tabs, active_tab_id, &data);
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
                    sync_ui(&chrome_webview, &tabs, active_tab_id, &data);
                }
                UserEvent::TabNewWindow { url } => {
                    let target = normalize_input(&url);
                    if let Ok(tab) = create_tab(next_tab_id, &target, &window, proxy.clone(), &data)
                    {
                        active_tab_id = tab.id;
                        next_tab_id += 1;
                        tabs.push(tab);
                        update_tab_visibility(&tabs, active_tab_id);
                        sync_ui(&chrome_webview, &tabs, active_tab_id, &data);
                    }
                }
                UserEvent::Ipc(cmd) => match cmd {
                    IpcCommand::UiReady => {
                        sync_ui(&chrome_webview, &tabs, active_tab_id, &data);
                    }
                    IpcCommand::NewTab { url } => {
                        let target = url
                            .as_deref()
                            .map(normalize_input)
                            .unwrap_or_else(|| "rustchrome://newtab".to_string());
                        if let Ok(tab) =
                            create_tab(next_tab_id, &target, &window, proxy.clone(), &data)
                        {
                            active_tab_id = tab.id;
                            next_tab_id += 1;
                            tabs.push(tab);
                            update_tab_visibility(&tabs, active_tab_id);
                            window.set_title("Tab mới - RustChrome");
                            sync_ui(&chrome_webview, &tabs, active_tab_id, &data);
                        }
                    }
                    IpcCommand::SwitchTab { id } => {
                        if let Some(tab) = tabs.iter().find(|t| t.id == id) {
                            active_tab_id = id;
                            window.set_title(&format!("{} - RustChrome", tab.title));
                            update_tab_visibility(&tabs, active_tab_id);
                            sync_ui(&chrome_webview, &tabs, active_tab_id, &data);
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
                            sync_ui(&chrome_webview, &tabs, active_tab_id, &data);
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
                            load_in_tab(tab, &target, &data);
                        }
                        sync_ui(&chrome_webview, &tabs, active_tab_id, &data);
                    }
                    IpcCommand::OpenInternal { page } => {
                        if let Some(tab) = tabs.iter_mut().find(|t| t.id == active_tab_id) {
                            load_in_tab(tab, &page, &data);
                            window.set_title(&format!("{} - RustChrome", tab.title));
                        }
                        sync_ui(&chrome_webview, &tabs, active_tab_id, &data);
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
                                load_in_tab(tab, &url, &data);
                            } else {
                                let _ = tab.webview.evaluate_script("location.reload()");
                            }
                        }
                    }
                    IpcCommand::ToggleBookmark => {
                        if let Some(tab) = tabs.iter().find(|t| t.id == active_tab_id) {
                            data.toggle_bookmark(tab.title.clone(), tab.url.clone());
                            refresh_internal_tabs(&mut tabs, &data);
                            sync_ui(&chrome_webview, &tabs, active_tab_id, &data);
                        }
                    }
                    IpcCommand::RemoveBookmark { url } => {
                        data.remove_bookmark(&url);
                        refresh_internal_tabs(&mut tabs, &data);
                        sync_ui(&chrome_webview, &tabs, active_tab_id, &data);
                    }
                    IpcCommand::ClearHistory => {
                        data.clear_history();
                        refresh_internal_tabs(&mut tabs, &data);
                        sync_ui(&chrome_webview, &tabs, active_tab_id, &data);
                    }
                    IpcCommand::ZoomDelta { delta } => {
                        if let Some(tab) = tabs.iter_mut().find(|t| t.id == active_tab_id) {
                            tab.zoom = (tab.zoom + delta).clamp(0.5, 2.5);
                            let _ = tab.webview.zoom(tab.zoom);
                        }
                        sync_ui(&chrome_webview, &tabs, active_tab_id, &data);
                    }
                    IpcCommand::ZoomReset => {
                        if let Some(tab) = tabs.iter_mut().find(|t| t.id == active_tab_id) {
                            tab.zoom = 1.0;
                            let _ = tab.webview.zoom(1.0);
                        }
                        sync_ui(&chrome_webview, &tabs, active_tab_id, &data);
                    }
                    IpcCommand::ToggleTheme => {
                        data.dark_mode = !data.dark_mode;
                        data.save();
                        refresh_internal_tabs(&mut tabs, &data);
                        sync_ui(&chrome_webview, &tabs, active_tab_id, &data);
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
                },
            },
            _ => {}
        }
    });
}
