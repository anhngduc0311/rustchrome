use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Bookmark {
    pub title: String,
    pub url: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HistoryEntry {
    pub title: String,
    pub url: String,
    pub timestamp: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct GoogleAuthData {
    #[serde(default)]
    pub client_id: String,
    #[serde(default)]
    pub client_secret: String,
    #[serde(default)]
    pub access_token: String,
    #[serde(default)]
    pub refresh_token: String,
    #[serde(default)]
    pub expires_at: u64,
    #[serde(default)]
    pub user_name: String,
    #[serde(default)]
    pub user_email: String,
    #[serde(default)]
    pub user_picture: String,
    #[serde(default)]
    pub drive_file_id: String,
    #[serde(default)]
    pub last_synced: u64,
}

impl GoogleAuthData {
    pub fn is_signed_in(&self) -> bool {
        !self.refresh_token.is_empty() || !self.access_token.is_empty()
    }

    pub fn sign_out(&mut self) {
        self.access_token.clear();
        self.refresh_token.clear();
        self.expires_at = 0;
        self.user_name.clear();
        self.user_email.clear();
        self.user_picture.clear();
        self.drive_file_id.clear();
        self.last_synced = 0;
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BrowserData {
    pub bookmarks: Vec<Bookmark>,
    pub history: Vec<HistoryEntry>,
    pub dark_mode: bool,
    #[serde(default)]
    pub google: GoogleAuthData,
}

impl Default for BrowserData {
    fn default() -> Self {
        Self {
            bookmarks: vec![
                Bookmark {
                    title: "Google".into(),
                    url: "https://www.google.com".into(),
                },
                Bookmark {
                    title: "YouTube".into(),
                    url: "https://www.youtube.com".into(),
                },
                Bookmark {
                    title: "GitHub".into(),
                    url: "https://github.com".into(),
                },
                Bookmark {
                    title: "Wikipedia".into(),
                    url: "https://vi.wikipedia.org".into(),
                },
                Bookmark {
                    title: "Rust Lang".into(),
                    url: "https://www.rust-lang.org".into(),
                },
            ],
            history: Vec::new(),
            dark_mode: true,
            google: GoogleAuthData::default(),
        }
    }
}

impl BrowserData {
    fn data_path() -> Option<PathBuf> {
        dirs::data_dir().map(|dir| dir.join("rustchrome").join("browser_data.json"))
    }

    pub fn load() -> Self {
        if let Some(path) = Self::data_path() {
            if let Ok(content) = fs::read_to_string(&path) {
                if let Ok(data) = serde_json::from_str::<Self>(&content) {
                    return data;
                }
            }
        }
        Self::default()
    }

    pub fn save(&self) {
        if let Some(path) = Self::data_path() {
            if let Some(parent) = path.parent() {
                let _ = fs::create_dir_all(parent);
            }
            if let Ok(json) = serde_json::to_string_pretty(self) {
                let _ = fs::write(path, json);
            }
        }
    }

    pub fn is_bookmarked(&self, url: &str) -> bool {
        let normalized = url.trim_end_matches('/');
        self.bookmarks
            .iter()
            .any(|b| b.url.trim_end_matches('/') == normalized)
    }

    pub fn toggle_bookmark(&mut self, title: String, url: String) -> bool {
        if url.starts_with("rustchrome://") || url.is_empty() {
            return false;
        }
        let normalized = url.trim_end_matches('/').to_string();
        if let Some(pos) = self
            .bookmarks
            .iter()
            .position(|b| b.url.trim_end_matches('/') == normalized)
        {
            self.bookmarks.remove(pos);
            self.save();
            false
        } else {
            let clean_title = if title.trim().is_empty() {
                url.clone()
            } else {
                title
            };
            self.bookmarks.push(Bookmark {
                title: clean_title,
                url,
            });
            self.save();
            true
        }
    }

    pub fn remove_bookmark(&mut self, url: &str) {
        let normalized = url.trim_end_matches('/');
        self.bookmarks
            .retain(|b| b.url.trim_end_matches('/') != normalized);
        self.save();
    }

    pub fn add_history(&mut self, title: String, url: String) {
        if !url.starts_with("http://") && !url.starts_with("https://") {
            return;
        }
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0);

        if let Some(last) = self.history.first_mut() {
            if last.url == url {
                if !title.trim().is_empty() {
                    last.title = title;
                }
                last.timestamp = now;
                self.save();
                return;
            }
        }

        let clean_title = if title.trim().is_empty() {
            url.clone()
        } else {
            title
        };

        self.history.insert(
            0,
            HistoryEntry {
                title: clean_title,
                url,
                timestamp: now,
            },
        );
        if self.history.len() > 500 {
            self.history.truncate(500);
        }
        self.save();
    }

    pub fn update_latest_history_title(&mut self, url: &str, title: &str) {
        if title.trim().is_empty() {
            return;
        }
        if let Some(entry) = self.history.iter_mut().find(|h| h.url == url) {
            if entry.title != title {
                entry.title = title.to_string();
                self.save();
            }
        }
    }

    pub fn clear_history(&mut self) {
        self.history.clear();
        self.save();
    }
}

/// Convert raw Omnibox input into a valid URL or Google Search query.
pub fn normalize_input(raw: &str) -> String {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return "rustchrome://newtab".to_string();
    }

    if trimmed.starts_with("rustchrome://")
        || trimmed.starts_with("http://")
        || trimmed.starts_with("https://")
        || trimmed.starts_with("file://")
        || trimmed.starts_with("about:")
    {
        return trimmed.to_string();
    }

    // Check if it looks like a URL / domain / localhost / IP
    let has_space = trimmed.contains(' ');
    if !has_space {
        let lower = trimmed.to_lowercase();
        if lower.starts_with("localhost")
            || lower.starts_with("127.0.0.1")
            || lower.starts_with("[::1]")
        {
            return format!("http://{trimmed}");
        }

        if trimmed.contains('.') {
            let candidate = format!("https://{trimmed}");
            if url::Url::parse(&candidate).is_ok() {
                return candidate;
            }
        }
    }

    // Otherwise treat as Google Search
    let encoded: String = url::form_urlencoded::byte_serialize(trimmed.as_bytes()).collect();
    format!("https://www.google.com/search?q={encoded}")
}

impl BrowserData {
    /// Merge remote bookmarks into local bookmarks without duplicates, returning how many new ones were added.
    pub fn merge_bookmarks(&mut self, incoming: &[Bookmark]) -> usize {
        let mut added = 0;
        for bm in incoming {
            if !self.is_bookmarked(&bm.url)
                && (bm.url.starts_with("http://") || bm.url.starts_with("https://"))
            {
                self.bookmarks.push(bm.clone());
                added += 1;
            }
        }
        if added > 0 {
            self.save();
        }
        added
    }

    /// Export bookmarks to Chrome-compatible Netscape Bookmark HTML format.
    pub fn export_bookmarks_html(&self) -> String {
        let mut out = String::from(
            "<!DOCTYPE NETSCAPE-Bookmark-file-1>\n\
             <!-- This is an automatically generated file. -->\n\
             <META HTTP-EQUIV=\"Content-Type\" CONTENT=\"text/html; charset=UTF-8\">\n\
             <TITLE>Bookmarks</TITLE>\n\
             <H1>Bookmarks</H1>\n\
             <DL><p>\n\
               <DT><H3>RustChrome Bookmarks</H3>\n\
               <DL><p>\n",
        );
        for bm in &self.bookmarks {
            let url = bm
                .url
                .replace('&', "&amp;")
                .replace('"', "&quot;");
            let title = bm
                .title
                .replace('&', "&amp;")
                .replace('<', "&lt;")
                .replace('>', "&gt;");
            out.push_str(&format!("    <DT><A HREF=\"{url}\">{title}</A>\n"));
        }
        out.push_str("  </DL><p>\n</DL><p>\n");
        out
    }

    /// Parse Chrome / Netscape exported bookmarks HTML and merge into local bookmarks.
    pub fn import_bookmarks_html(&mut self, html: &str) -> usize {
        let mut parsed = Vec::new();
        let lower = html.to_lowercase();
        let bytes = html.as_bytes();
        let mut pos = 0;

        while let Some(rel) = lower[pos..].find("<a ") {
            let tag_start = pos + rel;
            let Some(tag_end_rel) = lower[tag_start..].find('>') else {
                break;
            };
            let tag_end = tag_start + tag_end_rel;
            let tag_slice = &html[tag_start..tag_end];
            let tag_lower = &lower[tag_start..tag_end];

            if let Some(href_pos) = tag_lower.find("href=\"") {
                let val_start = href_pos + 6;
                if let Some(val_end_rel) = tag_slice[val_start..].find('"') {
                    let raw_url = decode_basic_entities(&tag_slice[val_start..val_start + val_end_rel]);
                    let text_start = tag_end + 1;
                    let text_end = lower[text_start..]
                        .find("</a>")
                        .map(|i| text_start + i)
                        .unwrap_or(bytes.len());
                    let raw_title = decode_basic_entities(html[text_start..text_end].trim());
                    let title = if raw_title.is_empty() {
                        raw_url.clone()
                    } else {
                        raw_title
                    };
                    if raw_url.starts_with("http://") || raw_url.starts_with("https://") {
                        parsed.push(Bookmark { title, url: raw_url });
                    }
                    pos = text_end;
                    continue;
                }
            }
            pos = tag_end + 1;
        }

        self.merge_bookmarks(&parsed)
    }
}

fn decode_basic_entities(s: &str) -> String {
    s.replace("&amp;", "&")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&#39;", "'")
}
