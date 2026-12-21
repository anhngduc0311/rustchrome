use crate::storage::Bookmark;
use tao::window::Window;

#[derive(Debug)]
pub enum ContextMenuAction {
    OpenUrl(String),
    OpenUrlNewTab(String),
    AddCurrentToFolder(Option<String>),
    MoveBookmarkToFolder { url: String, folder: Option<String> },
    PromptNewFolder { move_url: Option<String> },
    RemoveBookmark(String),
    DeleteFolder(String),
    OpenBookmarkManager,
}

#[cfg(target_os = "windows")]
mod win_menu {
    use super::*;
    use tao::platform::windows::WindowExtWindows;
    use windows::Win32::Foundation::{HWND, POINT};
    use windows::Win32::UI::WindowsAndMessaging::{
        AppendMenuW, CreatePopupMenu, DestroyMenu, GetCursorPos, SetForegroundWindow,
        TrackPopupMenu, HMENU, MF_POPUP, MF_SEPARATOR, MF_STRING, TPM_LEFTALIGN, TPM_RETURNCMD,
        TPM_RIGHTBUTTON, TPM_TOPALIGN,
    };
    use windows_core::HSTRING;

    fn append_item(menu: HMENU, id: usize, label: &str) {
        let hs = HSTRING::from(label);
        unsafe {
            let _ = AppendMenuW(menu, MF_STRING, id, &hs);
        }
    }

    fn append_sep(menu: HMENU) {
        unsafe {
            let _ = AppendMenuW(menu, MF_SEPARATOR, 0, None);
        }
    }

    fn run_popup(window: &Window, menu: HMENU) -> u32 {
        unsafe {
            let hwnd = HWND(window.hwnd() as *mut core::ffi::c_void);
            let mut pt = POINT::default();
            let _ = GetCursorPos(&mut pt);
            let _ = SetForegroundWindow(hwnd);
            let cmd = TrackPopupMenu(
                menu,
                TPM_LEFTALIGN | TPM_TOPALIGN | TPM_RETURNCMD | TPM_RIGHTBUTTON,
                pt.x,
                pt.y,
                None,
                hwnd,
                None,
            );
            let _ = DestroyMenu(menu);
            cmd.0 as u32
        }
    }

    /// Left-click on a Folder pill: shows all bookmarks inside the folder + quick actions.
    pub fn show_folder_dropdown(
        window: &Window,
        folder: &str,
        bookmarks: &[Bookmark],
    ) -> Option<ContextMenuAction> {
        unsafe {
            let menu = CreatePopupMenu().ok()?;
            let mut urls: Vec<String> = Vec::new();

            for bm in bookmarks.iter().filter(|b| b.folder.as_deref() == Some(folder)) {
                let id = 100 + urls.len();
                let mut label = bm.title.clone();
                if label.chars().count() > 48 {
                    label = format!("{}...", label.chars().take(45).collect::<String>());
                }
                append_item(menu, id, &label);
                urls.push(bm.url.clone());
            }

            if urls.is_empty() {
                append_item(menu, 0, "(Thư mục trống)");
            }

            append_sep(menu);
            append_item(menu, 1, &format!("➕ Thêm trang hiện tại vào \"{folder}\""));
            append_item(menu, 2, &format!("🗑 Xóa thư mục \"{folder}\""));

            let cmd = run_popup(window, menu);
            if cmd >= 100 {
                let idx = (cmd - 100) as usize;
                return urls.get(idx).cloned().map(ContextMenuAction::OpenUrl);
            }
            match cmd {
                1 => Some(ContextMenuAction::AddCurrentToFolder(Some(
                    folder.to_string(),
                ))),
                2 => Some(ContextMenuAction::DeleteFolder(folder.to_string())),
                _ => None,
            }
        }
    }

    /// Right-click on a Bookmark pill on the Bookmarks Bar.
    pub fn show_bookmark_context_menu(
        window: &Window,
        url: &str,
        folders: &[String],
    ) -> Option<ContextMenuAction> {
        unsafe {
            let menu = CreatePopupMenu().ok()?;
            append_item(menu, 1, "Mở trong tab mới");
            append_sep(menu);

            // Submenu: Move / Add to Folder
            let sub = CreatePopupMenu().ok()?;
            for (i, f) in folders.iter().enumerate() {
                append_item(sub, 200 + i, &format!("📁 {f}"));
            }
            if !folders.is_empty() {
                append_sep(sub);
            }
            append_item(sub, 2, "➕ Tạo thư mục mới & thêm vào...");

            let sub_title = HSTRING::from("📁 Thêm vào thư mục");
            let _ = AppendMenuW(menu, MF_POPUP, sub.0 as usize, &sub_title);

            append_sep(menu);
            append_item(menu, 3, "🗑 Xóa dấu trang");

            let cmd = run_popup(window, menu);
            if cmd >= 200 {
                let idx = (cmd - 200) as usize;
                if let Some(f) = folders.get(idx) {
                    return Some(ContextMenuAction::MoveBookmarkToFolder {
                        url: url.to_string(),
                        folder: Some(f.clone()),
                    });
                }
            }
            match cmd {
                1 => Some(ContextMenuAction::OpenUrlNewTab(url.to_string())),
                2 => Some(ContextMenuAction::PromptNewFolder {
                    move_url: Some(url.to_string()),
                }),
                3 => Some(ContextMenuAction::RemoveBookmark(url.to_string())),
                _ => None,
            }
        }
    }

    /// Right-click on a Folder pill on the Bookmarks Bar.
    pub fn show_folder_context_menu(window: &Window, folder: &str) -> Option<ContextMenuAction> {
        unsafe {
            let menu = CreatePopupMenu().ok()?;
            append_item(menu, 1, &format!("➕ Thêm trang hiện tại vào \"{folder}\""));
            append_sep(menu);
            append_item(menu, 2, "📁 Tạo thư mục mới...");
            append_item(menu, 3, &format!("🗑 Xóa thư mục \"{folder}\""));

            let cmd = run_popup(window, menu);
            match cmd {
                1 => Some(ContextMenuAction::AddCurrentToFolder(Some(
                    folder.to_string(),
                ))),
                2 => Some(ContextMenuAction::PromptNewFolder { move_url: None }),
                3 => Some(ContextMenuAction::DeleteFolder(folder.to_string())),
                _ => None,
            }
        }
    }

    /// Right-click on empty area of the Bookmarks Bar.
    pub fn show_bar_context_menu(window: &Window, folders: &[String]) -> Option<ContextMenuAction> {
        unsafe {
            let menu = CreatePopupMenu().ok()?;
            append_item(menu, 1, "➕ Thêm trang hiện tại vào thanh dấu trang");

            if !folders.is_empty() {
                let sub = CreatePopupMenu().ok()?;
                for (i, f) in folders.iter().enumerate() {
                    append_item(sub, 300 + i, &format!("📁 {f}"));
                }
                let sub_title = HSTRING::from("📁 Thêm trang hiện tại vào thư mục");
                let _ = AppendMenuW(menu, MF_POPUP, sub.0 as usize, &sub_title);
            }

            append_sep(menu);
            append_item(menu, 2, "📁 Tạo thư mục mới...");
            append_item(menu, 3, "📑 Quản lý dấu trang");

            let cmd = run_popup(window, menu);
            if cmd >= 300 {
                let idx = (cmd - 300) as usize;
                if let Some(f) = folders.get(idx) {
                    return Some(ContextMenuAction::AddCurrentToFolder(Some(f.clone())));
                }
            }
            match cmd {
                1 => Some(ContextMenuAction::AddCurrentToFolder(None)),
                2 => Some(ContextMenuAction::PromptNewFolder { move_url: None }),
                3 => Some(ContextMenuAction::OpenBookmarkManager),
                _ => None,
            }
        }
    }
}

#[cfg(target_os = "windows")]
pub use win_menu::{
    show_bar_context_menu, show_bookmark_context_menu, show_folder_context_menu,
    show_folder_dropdown,
};
