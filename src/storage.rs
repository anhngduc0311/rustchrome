use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Bookmark {
    pub title: String,
    pub url: String,
    #[serde(default)]
    pub folder: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HistoryEntry {
    pub title: String,
    pub url: String,
    pub timestamp: u64,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct SyncConfig {
    #[serde(default)]
    pub url: String,
    #[serde(default)]
    pub secret: String,
    #[serde(default)]
    pub auto_sync: bool,
    #[serde(default)]
    pub updated_at: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SyncPayload {
    pub bookmarks: Vec<Bookmark>,
    #[serde(default)]
    pub bookmark_folders: Vec<String>,
    #[serde(default)]
    pub bar_order: Vec<String>,
    #[serde(default)]
    pub updated_at: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BrowserData {
    pub bookmarks: Vec<Bookmark>,
    #[serde(default)]
    pub bookmark_folders: Vec<String>,
    #[serde(default)]
    pub bar_order: Vec<String>,
    #[serde(default)]
    pub search_history: Vec<String>,
    #[serde(default)]
    pub sync: SyncConfig,
    pub history: Vec<HistoryEntry>,
    pub dark_mode: bool,
}

impl Default for BrowserData {
    fn default() -> Self {
        Self {
            bookmarks: vec![
                Bookmark {
                    title: "Google".into(),
                    url: "https://www.google.com".into(),
                    folder: None,
                },
                Bookmark {
                    title: "YouTube".into(),
                    url: "https://www.youtube.com".into(),
                    folder: None,
                },
                Bookmark {
                    title: "GitHub".into(),
                    url: "https://github.com".into(),
                    folder: None,
                },
                Bookmark {
                    title: "Wikipedia".into(),
                    url: "https://vi.wikipedia.org".into(),
                    folder: None,
                },
                Bookmark {
                    title: "Rust Lang".into(),
                    url: "https://www.rust-lang.org".into(),
                    folder: None,
                },
            ],
            bookmark_folders: Vec::new(),
            bar_order: Vec::new(),
            search_history: Vec::new(),
            sync: SyncConfig::default(),
            history: Vec::new(),
            dark_mode: true,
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
                if let Ok(mut data) = serde_json::from_str::<Self>(&content) {
                    data.sync_bar_order();
                    return data;
                }
            }
        }
        let mut data = Self::default();
        data.sync_bar_order();
        data
    }

    pub fn sync_bar_order(&mut self) {
        let mut valid_keys: Vec<String> = Vec::new();
        for f in &self.bookmark_folders {
            valid_keys.push(format!("f:{f}"));
        }
        for bm in &self.bookmarks {
            if bm.folder.is_none() {
                valid_keys.push(format!("b:{}", bm.url));
            }
        }

        // Keep existing valid entries in their saved order (deduplicated)
        let mut next_order: Vec<String> = Vec::new();
        for k in &self.bar_order {
            if valid_keys.iter().any(|v| v == k) && !next_order.iter().any(|n| n == k) {
                next_order.push(k.clone());
            }
        }
        // Append any new items not yet tracked
        for v in valid_keys {
            if !next_order.iter().any(|n| n == &v) {
                next_order.push(v);
            }
        }
        self.bar_order = next_order;
    }

    pub fn touch_bookmarks_updated(&mut self) {
        self.sync.updated_at = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(1);
    }

    pub fn to_sync_payload(&self) -> SyncPayload {
        SyncPayload {
            bookmarks: self.bookmarks.clone(),
            bookmark_folders: self.bookmark_folders.clone(),
            bar_order: self.bar_order.clone(),
            updated_at: if self.sync.updated_at > 0 {
                self.sync.updated_at
            } else {
                SystemTime::now()
                    .duration_since(UNIX_EPOCH)
                    .map(|d| d.as_secs())
                    .unwrap_or(1)
            },
        }
    }

    pub fn apply_sync_payload(&mut self, remote: SyncPayload) {
        self.bookmarks = remote.bookmarks;
        self.bookmark_folders = remote.bookmark_folders;
        self.bar_order = remote.bar_order;
        self.sync.updated_at = remote.updated_at;
        self.sync_bar_order();
        self.save();
    }

    pub fn reorder_bar_item(&mut self, from_key: &str, to_key: &str, after: bool) {
        self.sync_bar_order();
        if from_key == to_key {
            return;
        }
        let Some(from_idx) = self.bar_order.iter().position(|k| k == from_key) else {
            return;
        };
        let item = self.bar_order.remove(from_idx);
        let Some(to_idx) = self.bar_order.iter().position(|k| k == to_key) else {
            self.bar_order.push(item);
            return;
        };
        let insert_idx = if after { to_idx + 1 } else { to_idx };
        self.bar_order
            .insert(insert_idx.min(self.bar_order.len()), item);
        self.touch_bookmarks_updated();
        self.save();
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
            self.sync_bar_order();
            self.touch_bookmarks_updated();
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
                folder: None,
            });
            self.sync_bar_order();
            self.touch_bookmarks_updated();
            self.save();
            true
        }
    }

    pub fn create_folder(&mut self, name: &str) -> Option<String> {
        let clean = name.trim().to_string();
        if clean.is_empty() {
            return None;
        }
        if !self.bookmark_folders.iter().any(|f| f.eq_ignore_ascii_case(&clean)) {
            self.bookmark_folders.push(clean.clone());
            self.sync_bar_order();
            self.touch_bookmarks_updated();
            self.save();
        }
        Some(clean)
    }

    pub fn delete_folder(&mut self, name: &str) {
        self.bookmark_folders.retain(|f| f != name);
        for bm in &mut self.bookmarks {
            if bm.folder.as_deref() == Some(name) {
                bm.folder = None;
            }
        }
        self.sync_bar_order();
        self.touch_bookmarks_updated();
        self.save();
    }

    pub fn move_bookmark_to_folder(&mut self, url: &str, folder: Option<String>) {
        if let Some(ref f) = folder {
            self.create_folder(f);
        }
        let normalized = url.trim_end_matches('/');
        if let Some(bm) = self
            .bookmarks
            .iter_mut()
            .find(|b| b.url.trim_end_matches('/') == normalized)
        {
            bm.folder = folder;
            self.sync_bar_order();
            self.touch_bookmarks_updated();
            self.save();
        }
    }

    pub fn reorder_bookmark(&mut self, from_url: &str, to_url: &str, after: bool) {
        let from_norm = from_url.trim_end_matches('/');
        let to_norm = to_url.trim_end_matches('/');
        if from_norm == to_norm {
            return;
        }
        let Some(from_idx) = self
            .bookmarks
            .iter()
            .position(|b| b.url.trim_end_matches('/') == from_norm)
        else {
            return;
        };
        let item = self.bookmarks.remove(from_idx);
        let Some(to_idx) = self
            .bookmarks
            .iter()
            .position(|b| b.url.trim_end_matches('/') == to_norm)
        else {
            self.bookmarks.push(item);
            return;
        };
        let insert_idx = if after { to_idx + 1 } else { to_idx };
        self.bookmarks.insert(insert_idx.min(self.bookmarks.len()), item);
        self.save();
    }

    pub fn reorder_folder(&mut self, from_folder: &str, to_folder: &str, after: bool) {
        if from_folder == to_folder {
            return;
        }
        let Some(from_idx) = self.bookmark_folders.iter().position(|f| f == from_folder) else {
            return;
        };
        let item = self.bookmark_folders.remove(from_idx);
        let Some(to_idx) = self.bookmark_folders.iter().position(|f| f == to_folder) else {
            self.bookmark_folders.push(item);
            return;
        };
        let insert_idx = if after { to_idx + 1 } else { to_idx };
        self.bookmark_folders
            .insert(insert_idx.min(self.bookmark_folders.len()), item);
        self.save();
    }

    pub fn add_or_move_bookmark(&mut self, title: String, url: String, folder: Option<String>) {
        if url.starts_with("rustchrome://") || url.is_empty() {
            return;
        }
        if let Some(ref f) = folder {
            self.create_folder(f);
        }
        let normalized = url.trim_end_matches('/');
        if let Some(bm) = self
            .bookmarks
            .iter_mut()
            .find(|b| b.url.trim_end_matches('/') == normalized)
        {
            bm.folder = folder;
            if !title.trim().is_empty() {
                bm.title = title;
            }
        } else {
            let clean_title = if title.trim().is_empty() {
                url.clone()
            } else {
                title
            };
            self.bookmarks.push(Bookmark {
                title: clean_title,
                url,
                folder,
            });
        }
        self.sync_bar_order();
        self.touch_bookmarks_updated();
        self.save();
    }

    pub fn remove_bookmark(&mut self, url: &str) {
        let normalized = url.trim_end_matches('/');
        self.bookmarks
            .retain(|b| b.url.trim_end_matches('/') != normalized);
        self.sync_bar_order();
        self.touch_bookmarks_updated();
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
        self.search_history.clear();
        self.save();
    }

    pub fn add_search_history(&mut self, raw_query: &str) {
        let q = raw_query.trim();
        if q.is_empty()
            || q.starts_with("http://")
            || q.starts_with("https://")
            || q.starts_with("rustchrome://")
        {
            return;
        }
        // Only save search queries (not direct domain navigations)
        if !q.contains(' ') && q.contains('.') {
            return;
        }
        self.search_history.retain(|s| !s.eq_ignore_ascii_case(q));
        self.search_history.insert(0, q.to_string());
        if self.search_history.len() > 100 {
            self.search_history.truncate(100);
        }
        self.save();
    }

    pub fn remove_search_history(&mut self, query: &str) {
        self.search_history.retain(|s| s != query);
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
            self.sync_bar_order();
            self.touch_bookmarks_updated();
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
                        parsed.push(Bookmark {
                            title,
                            url: raw_url,
                            folder: None,
                        });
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
