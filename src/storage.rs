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

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BrowserData {
    pub bookmarks: Vec<Bookmark>,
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
            dark_mode: false,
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
