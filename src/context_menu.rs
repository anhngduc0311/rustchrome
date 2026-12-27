#[derive(Debug)]
#[allow(dead_code)]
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
