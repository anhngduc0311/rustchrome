use crate::storage::SyncPayload;
use serde::Deserialize;

#[derive(Debug)]
pub enum SyncOutcome {
    Pulled(SyncPayload),
    Pushed(u64),
    UpToDate,
}

#[derive(Debug, Deserialize)]
struct PullResponse {
    #[serde(default)]
    empty: bool,
    #[serde(default)]
    bookmarks: Vec<crate::storage::Bookmark>,
    #[serde(default)]
    bookmark_folders: Vec<String>,
    #[serde(default)]
    bar_order: Vec<String>,
    #[serde(default)]
    updated_at: u64,
}

#[derive(Debug, Deserialize)]
struct PushResponse {
    #[serde(default)]
    updated_at: u64,
}

fn clean_url(raw: &str) -> Result<String, String> {
    let trimmed = raw.trim().trim_end_matches('/');
    if trimmed.is_empty() {
        return Err("Chưa nhập Sync URL.".to_string());
    }
    if !trimmed.starts_with("https://") && !trimmed.starts_with("http://") {
        return Err("Sync URL phải bắt đầu bằng https:// hoặc http://".to_string());
    }
    Ok(trimmed.to_string())
}

fn format_ureq_err(err: ureq::Error) -> String {
    match err {
        ureq::Error::Status(code, resp) => {
            let body = resp.into_string().unwrap_or_default();
            if code == 401 {
                "Sai mã bí mật (SYNC_SECRET) — máy chủ từ chối (401).".to_string()
            } else if !body.trim().is_empty() {
                format!("Lỗi máy chủ ({code}): {}", body.trim())
            } else {
                format!("Lỗi máy chủ HTTP {code}.")
            }
        }
        ureq::Error::Transport(t) => format!("Không kết nối được tới server đồng bộ: {t}"),
    }
}

pub fn pull_bookmarks(url: &str, secret: &str) -> Result<Option<SyncPayload>, String> {
    let endpoint = clean_url(url)?;
    let resp = ureq::get(&endpoint)
        .set("Authorization", &format!("Bearer {}", secret.trim()))
        .timeout(std::time::Duration::from_secs(12))
        .call()
        .map_err(format_ureq_err)?;

    let body = resp
        .into_string()
        .map_err(|e| format!("Không đọc được phản hồi từ server: {e}"))?;
    let parsed: PullResponse = serde_json::from_str(&body)
        .map_err(|e| format!("Dữ liệu JSON từ server không hợp lệ: {e}"))?;

    if parsed.empty {
        return Ok(None);
    }

    Ok(Some(SyncPayload {
        bookmarks: parsed.bookmarks,
        bookmark_folders: parsed.bookmark_folders,
        bar_order: parsed.bar_order,
        updated_at: parsed.updated_at,
    }))
}

pub fn push_bookmarks(url: &str, secret: &str, payload: &SyncPayload) -> Result<u64, String> {
    let endpoint = clean_url(url)?;
    let json_str = serde_json::to_string(payload)
        .map_err(|e| format!("Không đóng gói được dữ liệu đồng bộ: {e}"))?;

    let resp = ureq::post(&endpoint)
        .set("Authorization", &format!("Bearer {}", secret.trim()))
        .set("Content-Type", "application/json")
        .timeout(std::time::Duration::from_secs(12))
        .send_string(&json_str)
        .map_err(format_ureq_err)?;

    let body = resp
        .into_string()
        .map_err(|e| format!("Không đọc được phản hồi từ server: {e}"))?;
    let parsed: PushResponse = serde_json::from_str(&body).unwrap_or(PushResponse {
        updated_at: payload.updated_at,
    });
    Ok(if parsed.updated_at > 0 {
        parsed.updated_at
    } else {
        payload.updated_at
    })
}

pub fn sync_two_way(
    url: &str,
    secret: &str,
    local: SyncPayload,
) -> Result<SyncOutcome, String> {
    match pull_bookmarks(url, secret)? {
        None => {
            let ts = push_bookmarks(url, secret, &local)?;
            Ok(SyncOutcome::Pushed(ts))
        }
        Some(remote) => {
            if remote.updated_at > local.updated_at {
                Ok(SyncOutcome::Pulled(remote))
            } else if local.updated_at > remote.updated_at {
                let ts = push_bookmarks(url, secret, &local)?;
                Ok(SyncOutcome::Pushed(ts))
            } else {
                Ok(SyncOutcome::UpToDate)
            }
        }
    }
}
