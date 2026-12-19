use katana_core::document::Document;
use std::collections::VecDeque;
use std::path::PathBuf;
use std::time::Instant;

#[derive(Debug, PartialEq, Clone, Copy)]
pub enum ViewMode {
    PreviewOnly,
    CodeOnly,
    Split,
}

#[derive(Debug, PartialEq, Clone, Copy)]
pub struct SplitViewState {
    pub direction: katana_platform::SplitDirection,
    pub order: katana_platform::PaneOrder,
}

#[derive(Debug, PartialEq, Clone)]
pub struct TabViewMode {
    pub path: PathBuf,
    pub mode: ViewMode,
}

#[derive(Debug, PartialEq, Clone, serde::Serialize)]
pub struct TabGroup {
    pub id: String,
    pub name: String,
    pub color_hex: String,
    pub collapsed: bool,
    pub members: Vec<String>,
}

#[derive(serde::Deserialize)]
struct TabGroupHelper {
    id: String,
    name: String,
    color_hex: Option<String>,
    color: Option<String>,
    #[serde(default)]
    collapsed: bool,
    members: Vec<String>,
}

impl<'de> serde::Deserialize<'de> for TabGroup {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        let helper = TabGroupHelper::deserialize(deserializer)?;
        let mut color_hex = helper.color_hex.unwrap_or_else(|| "#4A90D9".to_string());

        if let Some(c) = helper.color {
            color_hex = match c.as_str() {
                "Blue" => "#4A90D9".to_string(),
                "Red" => "#D94A4A".to_string(),
                "Green" => "#4AD97A".to_string(),
                "Yellow" => "#D9A04A".to_string(),
                "Purple" => "#9B59B6".to_string(),
                "Gold" => "#F1C40F".to_string(),
                "Teal" => "#1ABC9C".to_string(),
                "Grey" | "Gray" => "#95A5A6".to_string(),
                _ => color_hex,
            };
        }

        Ok(TabGroup {
            id: helper.id,
            name: helper.name,
            color_hex,
            collapsed: helper.collapsed,
            members: helper.members,
        })
    }
}

#[derive(Debug, PartialEq, Clone)]
pub struct TabSplitState {
    pub path: PathBuf,
    pub state: SplitViewState,
}

pub struct DocumentState {
    pub open_documents: Vec<Document>,
    pub active_doc_idx: Option<usize>,
    pub tab_view_modes: Vec<TabViewMode>,
    pub tab_split_states: Vec<TabSplitState>,
    pub tab_groups: Vec<TabGroup>,
    pub recently_closed_tabs: VecDeque<(PathBuf, bool)>,
    pub scroll_to_active_tab: bool,
    pub last_auto_save: Option<Instant>,
    pub last_auto_refresh: Option<Instant>,
}

impl Default for DocumentState {
    fn default() -> Self {
        Self::new()
    }
}

impl DocumentState {
    pub const MAX_RECENTLY_CLOSED_TABS: usize = 10;

    pub fn new() -> Self {
        Self {
            open_documents: Vec::new(),
            active_doc_idx: None,
            tab_view_modes: Vec::new(),
            tab_split_states: Vec::new(),
            tab_groups: Vec::new(),
            recently_closed_tabs: VecDeque::with_capacity(Self::MAX_RECENTLY_CLOSED_TABS),
            scroll_to_active_tab: false,
            last_auto_save: None,
            last_auto_refresh: None,
        }
    }

    pub fn active_document(&self) -> Option<&Document> {
        self.active_doc_idx
            .and_then(|idx| self.open_documents.get(idx))
    }

    pub(crate) fn activate_and_reveal(&mut self, index: usize) {
        self.active_doc_idx = Some(index);
        self.scroll_to_active_tab = true;
    }

    pub fn cleanup_empty_groups(&mut self) {
        let open_paths: std::collections::HashSet<String> = self
            .open_documents
            .iter()
            .map(|d| d.path.to_string_lossy().to_string())
            .collect();
        for g in &mut self.tab_groups {
            g.members.retain(|m| open_paths.contains(m));
        }
        self.tab_groups.retain(|g| !g.members.is_empty());
    }

    pub fn replace_path_references(&mut self, previous: &std::path::Path, next: &std::path::Path) {
        for tab in &mut self.tab_view_modes {
            if tab.path == previous {
                tab.path = next.to_path_buf();
            }
        }
        for tab in &mut self.tab_split_states {
            if tab.path == previous {
                tab.path = next.to_path_buf();
            }
        }
        let previous = previous.to_string_lossy();
        let next = next.to_string_lossy().to_string();
        for group in &mut self.tab_groups {
            for member in &mut group.members {
                if member == &previous {
                    *member = next.clone();
                }
            }
        }
    }
}

impl TabGroup {
    pub const DEMO_ID: &'static str = "demo";

    /// Whether this is the built-in Demo group that users cannot add files to.
    pub fn is_demo(&self) -> bool {
        self.id == Self::DEMO_ID
    }
}

pub trait VirtualPathExt {
    /// `Katana://Demo/` prefix — part of the built-in Demo bundle.
    fn is_demo_path(&self) -> bool;
    /// `Katana://` prefix (includes Demo, Welcome, Guide, ChangeLog …).
    fn is_virtual_path(&self) -> bool;
}

impl VirtualPathExt for std::path::Path {
    fn is_demo_path(&self) -> bool {
        self.to_string_lossy().starts_with("Katana://Demo/")
    }

    fn is_virtual_path(&self) -> bool {
        self.to_string_lossy().starts_with("Katana://")
    }
}

#[cfg(test)]
#[path = "document_tests.rs"]
mod tests;
