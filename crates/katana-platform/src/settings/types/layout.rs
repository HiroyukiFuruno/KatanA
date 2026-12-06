use super::behavior::ActivityRailItem;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Default)]
pub enum PaneOrder {
    #[default]
    EditorFirst,
    PreviewFirst,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Default)]
pub enum SplitDirection {
    #[default]
    Horizontal,
    Vertical,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Default)]
pub enum TocPosition {
    #[default]
    Left,
    Right,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LayoutSettings {
    #[serde(default = "super::super::defaults::SettingsDefaultOps::true_default")]
    pub toc_visible: bool,
    #[serde(default)]
    pub toc_position: TocPosition,
    #[serde(default)]
    pub split_direction: SplitDirection,
    #[serde(default)]
    pub pane_order: PaneOrder,
    #[serde(default = "super::super::defaults::SettingsDefaultOps::true_default")]
    pub sidebar_visible: bool,
    #[serde(default = "super::super::defaults::SettingsDefaultOps::true_default")]
    pub toolbar_visible: bool,
    #[serde(default = "super::super::defaults::SettingsDefaultOps::true_default")]
    pub status_bar_visible: bool,
    #[serde(default)]
    pub active_pane_idx: usize,
    #[serde(default)]
    pub activity_rail_order: Vec<ActivityRailItem>,
    #[serde(default = "super::super::defaults::SettingsDefaultOps::true_default")]
    pub accordion_vertical_line: bool,
    /* WHY: Controls the default pin state of the TOC panel at startup.
     * false = starts collapsed (hover-only); true = starts pinned.
     * Key absent from JSON → false (never written back to settings). */
    #[serde(default)]
    pub toc_default_visible: bool,
    /* WHY: Controls the default pin state of the Explorer panel at startup.
     * true = starts pinned (default); false = starts collapsed (hover-only).
     * Key absent from JSON → true (never written back to settings). */
    #[serde(default = "super::super::defaults::SettingsDefaultOps::true_default")]
    pub explorer_default_visible: bool,
}

impl LayoutSettings {
    pub(crate) fn normalize(&mut self) {
        let required = [
            ActivityRailItem::AddWorkspace,
            ActivityRailItem::WorkspaceToggle,
        ];
        let defaults = [
            ActivityRailItem::AddWorkspace,
            ActivityRailItem::WorkspaceToggle,
            ActivityRailItem::ExplorerToggle,
            ActivityRailItem::Search,
            ActivityRailItem::History,
        ];

        /* WHY: Ensure required new workspace items are always at the top if they were previously missing */
        let mut new_order = required
            .into_iter()
            .filter(|item| !self.activity_rail_order.contains(item))
            .collect::<Vec<_>>();

        /* WHY: Keep the user's existing order, then append any missing defaults. */
        for item in self.activity_rail_order.iter().copied().chain(defaults) {
            if !new_order.contains(&item) {
                new_order.push(item);
            }
        }

        self.activity_rail_order = new_order;
    }
}

#[cfg(test)]
mod tests {
    use super::{ActivityRailItem as Item, LayoutSettings};

    #[test]
    fn normalize_preserves_order_and_adds_missing_workspace_actions() {
        let mut settings = LayoutSettings {
            activity_rail_order: vec![Item::Search, Item::WorkspaceToggle, Item::Search],
            ..Default::default()
        };
        settings.normalize();
        assert_eq!(
            settings.activity_rail_order,
            [
                Item::AddWorkspace,
                Item::Search,
                Item::WorkspaceToggle,
                Item::ExplorerToggle,
                Item::History
            ]
        );
    }

    #[test]
    fn normalize_keeps_existing_required_items_in_place() {
        let mut settings = LayoutSettings {
            activity_rail_order: vec![
                Item::History,
                Item::WorkspaceToggle,
                Item::AddWorkspace,
                Item::History,
            ],
            ..Default::default()
        };
        settings.normalize();
        assert_eq!(
            settings.activity_rail_order,
            [
                Item::History,
                Item::WorkspaceToggle,
                Item::AddWorkspace,
                Item::ExplorerToggle,
                Item::Search
            ]
        );
    }

    #[test]
    fn normalize_empty_order_restores_defaults() {
        let mut settings = LayoutSettings {
            activity_rail_order: Vec::new(),
            ..Default::default()
        };
        settings.normalize();
        assert_eq!(
            settings.activity_rail_order,
            [
                Item::AddWorkspace,
                Item::WorkspaceToggle,
                Item::ExplorerToggle,
                Item::Search,
                Item::History
            ]
        );
    }

    #[test]
    fn normalize_adds_missing_toggle_and_deduplicates_required_item() {
        let mut settings = LayoutSettings {
            activity_rail_order: vec![Item::AddWorkspace, Item::Search, Item::AddWorkspace],
            ..Default::default()
        };
        settings.normalize();
        assert_eq!(
            settings.activity_rail_order,
            [
                Item::WorkspaceToggle,
                Item::AddWorkspace,
                Item::Search,
                Item::ExplorerToggle,
                Item::History
            ]
        );
    }
}
