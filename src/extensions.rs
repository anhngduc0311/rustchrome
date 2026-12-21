use serde::{Deserialize, Serialize};
use std::fs;
use std::io::{Cursor, Read};
use std::path::{Path, PathBuf};
use wry::WebView;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExtensionInfo {
    pub id: String,
    pub name: String,
    pub enabled: bool,
}

pub fn extensions_root_dir() -> PathBuf {
    let dir = dirs::data_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join("rustchrome")
        .join("extensions");
    let _ = fs::create_dir_all(&dir);
    dir
}

/// Extracts a 32-character Chrome Web Store extension ID from either:
/// - a Chrome Web Store URL (e.g. https://chromewebstore.google.com/detail/adblock-for-youtube/cmedhionkhpnakcndndgjdbohmhepckk)
/// - or a raw 32-character ID (letters a-p)
pub fn extract_cws_extension_id(input: &str) -> Option<String> {
    let trimmed = input.trim();
    if is_valid_ext_id(trimmed) {
        return Some(trimmed.to_lowercase());
    }

    if let Ok(parsed) = url::Url::parse(trimmed) {
        let host = parsed.host_str().unwrap_or("").to_lowercase();
        if host.contains("chromewebstore.google.com") || host.contains("chrome.google.com") {
            if let Some(segments) = parsed.path_segments() {
                for seg in segments {
                    if is_valid_ext_id(seg) {
                        return Some(seg.to_lowercase());
                    }
                }
            }
        }
    }

    None
}

fn is_valid_ext_id(s: &str) -> bool {
    s.len() == 32 && s.chars().all(|c| ('a'..='p').contains(&c.to_ascii_lowercase()))
}

/// Downloads a Chrome extension `.crx` from Google's public CRX endpoint
/// and extracts it as an unpacked extension folder under `%APPDATA%\rustchrome\extensions\<ext_id>`.
pub fn download_and_extract_crx(ext_id: &str) -> Result<PathBuf, String> {
    if !is_valid_ext_id(ext_id) {
        return Err("ID tiện ích không hợp lệ (cần đúng 32 ký tự a-p).".to_string());
    }

    let crx_url = format!(
        "https://clients2.google.com/service/update2/crx?response=redirect&prodversion=131.0.0.0&acceptformat=crx2,crx3&x=id%3D{ext_id}%26uc"
    );

    let response = ureq::get(&crx_url)
        .set(
            "User-Agent",
            "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0.0.0 Safari/537.36",
        )
        .call()
        .map_err(|e| format!("Không thể tải tiện ích từ Chrome Web Store: {e}"))?;

    let mut bytes = Vec::new();
    response
        .into_reader()
        .take(80 * 1024 * 1024) // max 80MB
        .read_to_end(&mut bytes)
        .map_err(|e| format!("Lỗi đọc dữ liệu CRX: {e}"))?;

    if bytes.len() < 16 {
        return Err("Tệp tiện ích tải về bị rỗng hoặc không hợp lệ.".to_string());
    }

    let zip_start = locate_zip_start(&bytes)
        .ok_or_else(|| "Không tìm thấy nội dung ZIP bên trong gói CRX.".to_string())?;

    let target_dir = extensions_root_dir().join(ext_id);
    if target_dir.exists() {
        let _ = fs::remove_dir_all(&target_dir);
    }
    fs::create_dir_all(&target_dir)
        .map_err(|e| format!("Không thể tạo thư mục tiện ích: {e}"))?;

    let cursor = Cursor::new(&bytes[zip_start..]);
    let mut archive =
        zip::ZipArchive::new(cursor).map_err(|e| format!("Lỗi giải nén gói tiện ích: {e}"))?;

    for i in 0..archive.len() {
        let mut file = archive
            .by_index(i)
            .map_err(|e| format!("Lỗi đọc mục trong gói ZIP: {e}"))?;

        let Some(rel_path) = file.enclosed_name().map(|p| p.to_path_buf()) else {
            continue;
        };

        let out_path = target_dir.join(rel_path);
        if file.is_dir() {
            let _ = fs::create_dir_all(&out_path);
        } else {
            if let Some(parent) = out_path.parent() {
                let _ = fs::create_dir_all(parent);
            }
            let mut out_file = fs::File::create(&out_path)
                .map_err(|e| format!("Không thể ghi file {}: {e}", out_path.display()))?;
            std::io::copy(&mut file, &mut out_file)
                .map_err(|e| format!("Lỗi giải nén file: {e}"))?;
        }
    }

    if !target_dir.join("manifest.json").exists() {
        let _ = fs::remove_dir_all(&target_dir);
        return Err("Gói tiện ích không chứa manifest.json hợp lệ.".to_string());
    }

    Ok(target_dir)
}

fn locate_zip_start(bytes: &[u8]) -> Option<usize> {
    // Standard CRX2 / CRX3 header starts with "Cr24"
    if bytes.len() >= 12 && &bytes[0..4] == b"Cr24" {
        let version = u32::from_le_bytes([bytes[4], bytes[5], bytes[6], bytes[7]]);
        if version == 3 {
            let header_len = u32::from_le_bytes([bytes[8], bytes[9], bytes[10], bytes[11]]) as usize;
            let offset = 12 + header_len;
            if offset + 4 <= bytes.len() && &bytes[offset..offset + 4] == b"PK\x03\x04" {
                return Some(offset);
            }
        } else if version == 2 && bytes.len() >= 16 {
            let pub_len = u32::from_le_bytes([bytes[8], bytes[9], bytes[10], bytes[11]]) as usize;
            let sig_len = u32::from_le_bytes([bytes[12], bytes[13], bytes[14], bytes[15]]) as usize;
            let offset = 16 + pub_len + sig_len;
            if offset + 4 <= bytes.len() && &bytes[offset..offset + 4] == b"PK\x03\x04" {
                return Some(offset);
            }
        }
    }

    // Fallback: locate PK\x03\x04 magic
    bytes.windows(4).position(|w| w == b"PK\x03\x04")
}

#[cfg(target_os = "windows")]
mod win_impl {
    use super::*;
    use webview2_com::Microsoft::Web::WebView2::Win32::{
        ICoreWebView2BrowserExtension, ICoreWebView2Profile7, ICoreWebView2_13,
    };
    use webview2_com::{
        take_pwstr, BrowserExtensionEnableCompletedHandler, BrowserExtensionRemoveCompletedHandler,
        ProfileAddBrowserExtensionCompletedHandler, ProfileGetBrowserExtensionsCompletedHandler,
    };
    use windows_core::{Interface, BOOL, HSTRING, PWSTR};
    use wry::WebViewExtWindows;

    fn get_profile7(webview: &WebView) -> Result<ICoreWebView2Profile7, String> {
        unsafe {
            let controller = webview.controller();
            let core = controller
                .CoreWebView2()
                .map_err(|e| format!("CoreWebView2 error: {e}"))?;
            let core13: ICoreWebView2_13 = core
                .cast()
                .map_err(|e| format!("ICoreWebView2_13 không được hỗ trợ: {e}"))?;
            let profile = core13
                .Profile()
                .map_err(|e| format!("Không lấy được WebView2 Profile: {e}"))?;
            profile
                .cast::<ICoreWebView2Profile7>()
                .map_err(|e| format!("WebView2 Runtime cần cập nhật để hỗ trợ Extension: {e}"))
        }
    }

    fn read_ext_info(ext: &ICoreWebView2BrowserExtension) -> ExtensionInfo {
        unsafe {
            let mut id_ptr = PWSTR::null();
            let id = if ext.Id(&mut id_ptr).is_ok() {
                take_pwstr(id_ptr)
            } else {
                String::new()
            };

            let mut name_ptr = PWSTR::null();
            let name = if ext.Name(&mut name_ptr).is_ok() {
                take_pwstr(name_ptr)
            } else {
                id.clone()
            };

            let mut enabled = BOOL(0);
            let _ = ext.IsEnabled(&mut enabled);

            ExtensionInfo {
                id,
                name,
                enabled: enabled.as_bool(),
            }
        }
    }

    pub fn add_extension(
        webview: &WebView,
        folder: &Path,
        on_done: impl FnOnce(Result<ExtensionInfo, String>) + 'static,
    ) {
        let profile = match get_profile7(webview) {
            Ok(p) => p,
            Err(e) => {
                on_done(Err(e));
                return;
            }
        };

        let path_hs = HSTRING::from(folder);
        let mut cb = Some(on_done);
        let handler = ProfileAddBrowserExtensionCompletedHandler::create(Box::new(
            move |error_code, ext_opt| {
                if let Some(done) = cb.take() {
                    if let Err(e) = error_code {
                        done(Err(format!("WebView2 từ chối tiện ích: {e}")));
                    } else if let Some(ext) = ext_opt {
                        done(Ok(read_ext_info(&ext)));
                    } else {
                        done(Err("Không nhận được thông tin tiện ích sau khi cài.".into()));
                    }
                }
                Ok(())
            },
        ));

        if let Err(e) = unsafe { profile.AddBrowserExtension(&path_hs, &handler) } {
            // Note: handler callback won't fire if AddBrowserExtension fails synchronously.
            let _ = e;
        }
    }

    pub fn list_extensions(webview: &WebView, on_done: impl FnOnce(Vec<ExtensionInfo>) + 'static) {
        let profile = match get_profile7(webview) {
            Ok(p) => p,
            Err(_) => {
                on_done(Vec::new());
                return;
            }
        };

        let mut cb = Some(on_done);
        let handler = ProfileGetBrowserExtensionsCompletedHandler::create(Box::new(
            move |error_code, list_opt| {
                let mut result = Vec::new();
                if error_code.is_ok() {
                    if let Some(list) = list_opt {
                        unsafe {
                            let mut count = 0u32;
                            if list.Count(&mut count).is_ok() {
                                for i in 0..count {
                                    if let Ok(ext) = list.GetValueAtIndex(i) {
                                        result.push(read_ext_info(&ext));
                                    }
                                }
                            }
                        }
                    }
                }
                if let Some(done) = cb.take() {
                    done(result);
                }
                Ok(())
            },
        ));

        let _ = unsafe { profile.GetBrowserExtensions(&handler) };
    }

    pub fn set_extension_enabled(
        webview: &WebView,
        target_id: String,
        enabled: bool,
        on_done: impl FnOnce(Result<(), String>) + 'static,
    ) {
        let profile = match get_profile7(webview) {
            Ok(p) => p,
            Err(e) => {
                on_done(Err(e));
                return;
            }
        };

        let mut cb = Some(on_done);
        let handler = ProfileGetBrowserExtensionsCompletedHandler::create(Box::new(
            move |error_code, list_opt| {
                if error_code.is_ok() {
                    if let Some(list) = list_opt {
                        unsafe {
                            let mut count = 0u32;
                            if list.Count(&mut count).is_ok() {
                                for i in 0..count {
                                    if let Ok(ext) = list.GetValueAtIndex(i) {
                                        let info = read_ext_info(&ext);
                                        if info.id == target_id {
                                            let mut done_opt = cb.take();
                                            let en_handler =
                                                BrowserExtensionEnableCompletedHandler::create(
                                                    Box::new(move |res| {
                                                        if let Some(done) = done_opt.take() {
                                                            done(res.map_err(|e| e.to_string()));
                                                        }
                                                        Ok(())
                                                    }),
                                                );
                                            let _ = ext.Enable(enabled, &en_handler);
                                            return Ok(());
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
                if let Some(done) = cb.take() {
                    done(Err("Không tìm thấy tiện ích.".into()));
                }
                Ok(())
            },
        ));

        let _ = unsafe { profile.GetBrowserExtensions(&handler) };
    }

    pub fn remove_extension(
        webview: &WebView,
        target_id: String,
        on_done: impl FnOnce(Result<(), String>) + 'static,
    ) {
        let profile = match get_profile7(webview) {
            Ok(p) => p,
            Err(e) => {
                on_done(Err(e));
                return;
            }
        };

        let mut cb = Some(on_done);
        let handler = ProfileGetBrowserExtensionsCompletedHandler::create(Box::new(
            move |error_code, list_opt| {
                if error_code.is_ok() {
                    if let Some(list) = list_opt {
                        unsafe {
                            let mut count = 0u32;
                            if list.Count(&mut count).is_ok() {
                                for i in 0..count {
                                    if let Ok(ext) = list.GetValueAtIndex(i) {
                                        let info = read_ext_info(&ext);
                                        if info.id == target_id {
                                            let mut done_opt = cb.take();
                                            let rm_handler =
                                                BrowserExtensionRemoveCompletedHandler::create(
                                                    Box::new(move |res| {
                                                        if let Some(done) = done_opt.take() {
                                                            done(res.map_err(|e| e.to_string()));
                                                        }
                                                        Ok(())
                                                    }),
                                                );
                                            let _ = ext.Remove(&rm_handler);
                                            return Ok(());
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
                if let Some(done) = cb.take() {
                    done(Err("Không tìm thấy tiện ích để xóa.".into()));
                }
                Ok(())
            },
        ));

        let _ = unsafe { profile.GetBrowserExtensions(&handler) };
    }
}

#[cfg(target_os = "windows")]
pub use win_impl::{add_extension, list_extensions, remove_extension, set_extension_enabled};
