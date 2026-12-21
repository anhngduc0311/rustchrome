use crate::storage::{Bookmark, GoogleAuthData};
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use base64::Engine;
use rand::Rng;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::io::{Read, Write};
use std::net::TcpListener;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

const SYNC_FILE_NAME: &str = "rustchrome_bookmarks.json";

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CloudSyncPayload {
    pub bookmarks: Vec<Bookmark>,
    pub dark_mode: bool,
    pub updated_at: u64,
}

#[derive(Debug)]
pub struct SyncResult {
    pub auth: GoogleAuthData,
    pub merged_bookmarks: Vec<Bookmark>,
    pub added_from_cloud: usize,
    pub message: String,
}

#[derive(Deserialize)]
struct TokenResponse {
    access_token: String,
    #[serde(default)]
    refresh_token: Option<String>,
    #[serde(default = "default_expires_in")]
    expires_in: u64,
}

fn default_expires_in() -> u64 {
    3600
}

#[derive(Deserialize)]
struct UserInfoResponse {
    #[serde(default)]
    name: String,
    #[serde(default)]
    email: String,
    #[serde(default)]
    picture: String,
}

#[derive(Deserialize)]
struct DriveListResponse {
    #[serde(default)]
    files: Vec<DriveFile>,
}

#[derive(Deserialize)]
struct DriveFile {
    id: String,
}

fn now_secs() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

fn generate_pkce() -> (String, String) {
    let mut rng = rand::thread_rng();
    let random_bytes: Vec<u8> = (0..48).map(|_| rng.gen::<u8>()).collect();
    let verifier = URL_SAFE_NO_PAD.encode(&random_bytes);
    let challenge = URL_SAFE_NO_PAD.encode(Sha256::digest(verifier.as_bytes()));
    (verifier, challenge)
}

fn open_in_system_browser(url: &str) {
    #[cfg(target_os = "windows")]
    {
        let _ = std::process::Command::new("cmd")
            .args(["/C", "start", "", url])
            .spawn();
    }
}

/// Interactive Google OAuth 2.0 (Loopback + PKCE S256) sign-in flow, followed by initial Drive sync.
pub fn sign_in_and_sync(
    mut auth: GoogleAuthData,
    local_bookmarks: Vec<Bookmark>,
    dark_mode: bool,
) -> Result<SyncResult, String> {
    let client_id = auth.client_id.trim().to_string();
    if client_id.is_empty() {
        return Err(
            "Chưa cấu hình Google OAuth Client ID. Hãy nhập Client ID ở mục Cấu hình bên dưới."
                .to_string(),
        );
    }

    let listener = TcpListener::bind("127.0.0.1:0")
        .map_err(|e| format!("Không thể mở cổng loopback OAuth: {e}"))?;
    let port = listener
        .local_addr()
        .map_err(|e| format!("Lỗi địa chỉ loopback: {e}"))?
        .port();
    let redirect_uri = format!("http://127.0.0.1:{port}/callback");

    let (code_verifier, code_challenge) = generate_pkce();
    let state: String = URL_SAFE_NO_PAD.encode(rand::thread_rng().gen::<[u8; 16]>());

    let scopes = "openid email profile https://www.googleapis.com/auth/drive.appdata";
    let auth_url = format!(
        "https://accounts.google.com/o/oauth2/v2/auth?client_id={}&redirect_uri={}&response_type=code&scope={}&access_type=offline&prompt=consent&code_challenge={}&code_challenge_method=S256&state={}",
        urlencoding_encode(&client_id),
        urlencoding_encode(&redirect_uri),
        urlencoding_encode(scopes),
        urlencoding_encode(&code_challenge),
        urlencoding_encode(&state),
    );

    open_in_system_browser(&auth_url);

    // Wait up to 3 minutes for the OAuth callback
    listener
        .set_nonblocking(false)
        .map_err(|e| format!("Lỗi socket: {e}"))?;

    let code = wait_for_oauth_code(&listener, &state, Duration::from_secs(180))?;

    // Exchange authorization code for tokens
    let mut params: Vec<(&str, &str)> = vec![
        ("code", &code),
        ("client_id", &client_id),
        ("redirect_uri", &redirect_uri),
        ("grant_type", "authorization_code"),
        ("code_verifier", &code_verifier),
    ];
    let client_secret = auth.client_secret.trim().to_string();
    if !client_secret.is_empty() {
        params.push(("client_secret", &client_secret));
    }

    let token_resp = ureq::post("https://oauth2.googleapis.com/token")
        .send_form(&params)
        .map_err(|e| format!("Đổi mã OAuth thất bại (kiểm tra lại Client ID / Client Secret): {e}"))?;
    let token_res: TokenResponse = serde_json::from_reader(token_resp.into_reader())
        .map_err(|e| format!("Lỗi đọc phản hồi token Google: {e}"))?;

    auth.access_token = token_res.access_token;
    if let Some(rt) = token_res.refresh_token {
        auth.refresh_token = rt;
    }
    auth.expires_at = now_secs() + token_res.expires_in.saturating_sub(60);

    // Fetch Google user profile
    if let Ok(resp) = ureq::get("https://www.googleapis.com/oauth2/v3/userinfo")
        .set("Authorization", &format!("Bearer {}", auth.access_token))
        .call()
    {
        if let Ok(info) = serde_json::from_reader::<_, UserInfoResponse>(resp.into_reader()) {
            auth.user_name = info.name;
            auth.user_email = info.email;
            auth.user_picture = info.picture;
        }
    }

    sync_bookmarks_with_drive(auth, local_bookmarks, dark_mode)
}

fn wait_for_oauth_code(
    listener: &TcpListener,
    expected_state: &str,
    timeout: Duration,
) -> Result<String, String> {
    let deadline = std::time::Instant::now() + timeout;
    listener.set_nonblocking(true).ok();

    loop {
        if std::time::Instant::now() > deadline {
            return Err("Hết thời gian chờ đăng nhập Google (3 phút).".to_string());
        }

        match listener.accept() {
            Ok((mut stream, _)) => {
                stream.set_read_timeout(Some(Duration::from_secs(5))).ok();
                let mut buf = [0u8; 4096];
                let n = stream.read(&mut buf).unwrap_or(0);
                let req = String::from_utf8_lossy(&buf[..n]);
                let first_line = req.lines().next().unwrap_or("");
                let path = first_line.split_whitespace().nth(1).unwrap_or("");

                if !path.starts_with("/callback") {
                    let _ = stream.write_all(b"HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\n\r\n");
                    continue;
                }

                let full_url = format!("http://127.0.0.1{path}");
                let parsed = url::Url::parse(&full_url)
                    .map_err(|_| "Callback URL không hợp lệ.".to_string())?;

                let mut code = None;
                let mut state = None;
                let mut error = None;
                for (k, v) in parsed.query_pairs() {
                    match k.as_ref() {
                        "code" => code = Some(v.into_owned()),
                        "state" => state = Some(v.into_owned()),
                        "error" => error = Some(v.into_owned()),
                        _ => {}
                    }
                }

                let (body, result) = if let Some(err) = error {
                    (
                        format!("<html><body style='font-family:Segoe UI,sans-serif;text-align:center;padding:60px;background:#0e1015;color:#eef4ff'><h2>Đăng nhập bị hủy</h2><p>{err}</p></body></html>"),
                        Err(format!("Google OAuth trả về lỗi: {err}")),
                    )
                } else if state.as_deref() != Some(expected_state) {
                    (
                        "<html><body style='font-family:Segoe UI,sans-serif;text-align:center;padding:60px;background:#0e1015;color:#eef4ff'><h2>Lỗi bảo mật OAuth state</h2></body></html>".to_string(),
                        Err("OAuth state không khớp.".to_string()),
                    )
                } else if let Some(c) = code {
                    (
                        "<html><body style='font-family:Segoe UI,sans-serif;text-align:center;padding:60px;background:#0e1015;color:#eef4ff'><h2 style='color:#81c995'>&#10004; Đăng nhập RustChrome thành công!</h2><p>Bạn có thể đóng tab này và quay lại cửa sổ RustChrome.</p></body></html>".to_string(),
                        Ok(c),
                    )
                } else {
                    (
                        "<html><body style='font-family:Segoe UI,sans-serif;text-align:center;padding:60px;background:#0e1015;color:#eef4ff'><h2>Thiếu mã xác thực</h2></body></html>".to_string(),
                        Err("Không nhận được authorization code từ Google.".to_string()),
                    )
                };

                let http_resp = format!(
                    "HTTP/1.1 200 OK\r\nContent-Type: text/html; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                    body.len(),
                    body
                );
                let _ = stream.write_all(http_resp.as_bytes());
                let _ = stream.flush();
                return result;
            }
            Err(ref e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                std::thread::sleep(Duration::from_millis(120));
            }
            Err(e) => return Err(format!("Lỗi kết nối loopback: {e}")),
        }
    }
}

fn ensure_valid_access_token(auth: &mut GoogleAuthData) -> Result<(), String> {
    if !auth.access_token.is_empty() && now_secs() < auth.expires_at {
        return Ok(());
    }
    if auth.refresh_token.is_empty() || auth.client_id.trim().is_empty() {
        return Err("Phiên đăng nhập Google đã hết hạn. Vui lòng đăng nhập lại.".to_string());
    }

    let client_id = auth.client_id.trim().to_string();
    let refresh_token = auth.refresh_token.clone();
    let mut params: Vec<(&str, &str)> = vec![
        ("client_id", &client_id),
        ("refresh_token", &refresh_token),
        ("grant_type", "refresh_token"),
    ];
    let client_secret = auth.client_secret.trim().to_string();
    if !client_secret.is_empty() {
        params.push(("client_secret", &client_secret));
    }

    let token_resp = ureq::post("https://oauth2.googleapis.com/token")
        .send_form(&params)
        .map_err(|e| format!("Không thể làm mới token Google: {e}"))?;
    let token_res: TokenResponse = serde_json::from_reader(token_resp.into_reader())
        .map_err(|e| format!("Lỗi đọc token làm mới: {e}"))?;

    auth.access_token = token_res.access_token;
    auth.expires_at = now_secs() + token_res.expires_in.saturating_sub(60);
    Ok(())
}

/// Two-way bookmark sync with Google Drive `appDataFolder`.
pub fn sync_bookmarks_with_drive(
    mut auth: GoogleAuthData,
    local_bookmarks: Vec<Bookmark>,
    dark_mode: bool,
) -> Result<SyncResult, String> {
    ensure_valid_access_token(&mut auth)?;
    let bearer = format!("Bearer {}", auth.access_token);

    // 1. Find existing sync file in appDataFolder
    let query = format!("name='{SYNC_FILE_NAME}' and trashed=false");
    let list_url = format!(
        "https://www.googleapis.com/drive/v3/files?spaces=appDataFolder&q={}&fields=files(id,name)",
        urlencoding_encode(&query)
    );

    let list_resp = ureq::get(&list_url)
        .set("Authorization", &bearer)
        .call()
        .map_err(|e| format!("Không thể truy cập Google Drive API (hãy chắc chắn đã bật Google Drive API trên Google Cloud Console): {e}"))?;
    let list_res: DriveListResponse = serde_json::from_reader(list_resp.into_reader())
        .map_err(|e| format!("Lỗi đọc danh sách Drive: {e}"))?;

    let mut merged = local_bookmarks;
    let mut added_from_cloud = 0usize;

    if let Some(remote_file) = list_res.files.first() {
        auth.drive_file_id = remote_file.id.clone();
        // Download remote bookmarks and merge
        let dl_url = format!(
            "https://www.googleapis.com/drive/v3/files/{}?alt=media",
            remote_file.id
        );
        if let Ok(resp) = ureq::get(&dl_url).set("Authorization", &bearer).call() {
            if let Ok(remote_payload) = serde_json::from_reader::<_, CloudSyncPayload>(resp.into_reader()) {
                for rbm in remote_payload.bookmarks {
                    let norm = rbm.url.trim_end_matches('/');
                    let exists = merged.iter().any(|b| b.url.trim_end_matches('/') == norm);
                    if !exists && (rbm.url.starts_with("http://") || rbm.url.starts_with("https://"))
                    {
                        merged.push(rbm);
                        added_from_cloud += 1;
                    }
                }
            }
        }

        // Upload merged payload via PATCH
        let payload = CloudSyncPayload {
            bookmarks: merged.clone(),
            dark_mode,
            updated_at: now_secs(),
        };
        let json_body = serde_json::to_string(&payload).map_err(|e| e.to_string())?;
        let patch_url = format!(
            "https://www.googleapis.com/upload/drive/v3/files/{}?uploadType=media",
            auth.drive_file_id
        );
        ureq::request("PATCH", &patch_url)
            .set("Authorization", &bearer)
            .set("Content-Type", "application/json; charset=UTF-8")
            .send_string(&json_body)
            .map_err(|e| format!("Lỗi cập nhật dấu trang lên Google Drive: {e}"))?;
    } else {
        // Create new file in appDataFolder via multipart/related upload
        let payload = CloudSyncPayload {
            bookmarks: merged.clone(),
            dark_mode,
            updated_at: now_secs(),
        };
        let json_body = serde_json::to_string(&payload).map_err(|e| e.to_string())?;
        let boundary = "rustchrome_sync_boundary_7f9a";
        let metadata = format!(
            r#"{{"name":"{SYNC_FILE_NAME}","parents":["appDataFolder"]}}"#
        );
        let multipart_body = format!(
            "--{boundary}\r\nContent-Type: application/json; charset=UTF-8\r\n\r\n{metadata}\r\n--{boundary}\r\nContent-Type: application/json; charset=UTF-8\r\n\r\n{json_body}\r\n--{boundary}--\r\n"
        );

        let create_resp = ureq::post(
            "https://www.googleapis.com/upload/drive/v3/files?uploadType=multipart&fields=id",
        )
        .set("Authorization", &bearer)
        .set(
            "Content-Type",
            &format!("multipart/related; boundary={boundary}"),
        )
        .send_string(&multipart_body)
        .map_err(|e| format!("Lỗi tạo file đồng bộ trên Google Drive: {e}"))?;
        let created: DriveFile = serde_json::from_reader(create_resp.into_reader())
            .map_err(|e| format!("Lỗi đọc phản hồi tạo file Drive: {e}"))?;

        auth.drive_file_id = created.id;
    }

    auth.last_synced = now_secs();
    let msg = if added_from_cloud > 0 {
        format!(
            "Đồng bộ thành công! Đã tải thêm {added_from_cloud} dấu trang từ Google Drive (tổng {} dấu trang).",
            merged.len()
        )
    } else {
        format!(
            "Đồng bộ thành công lên Google Drive ({} dấu trang).",
            merged.len()
        )
    };

    Ok(SyncResult {
        auth,
        merged_bookmarks: merged,
        added_from_cloud,
        message: msg,
    })
}

fn urlencoding_encode(s: &str) -> String {
    url::form_urlencoded::byte_serialize(s.as_bytes()).collect()
}
