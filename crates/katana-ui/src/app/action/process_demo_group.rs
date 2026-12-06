use crate::app::preview::PreviewOps;
use crate::shell::KatanaApp;
use std::path::{Path, PathBuf};

impl KatanaApp {
    fn open_embedded_demo_asset(
        &mut self,
        asset: super::demo_bundle::DemoAsset,
        path: &Path,
    ) -> usize {
        let super::demo_bundle::DemoAsset {
            content,
            is_reference,
            ..
        } = asset;

        /* WHY: Update an already-open document instead of creating a duplicate. */
        let mut found_idx = None;
        for (i, doc) in self.state.document.open_documents.iter_mut().enumerate() {
            if doc.path == path {
                doc.is_reference = is_reference;
                found_idx = Some(i);
                break;
            }
        }

        if let Some(i) = found_idx {
            i
        } else {
            /* WHY: Create the document directly from embedded content.
            No filesystem read needed — content is already in the binary. */
            let mut doc = katana_core::document::Document::new(path.to_path_buf(), content);
            doc.is_reference = is_reference;
            self.state.document.open_documents.push(doc);
            self.state.initialize_tab_split_state(path.to_path_buf());
            self.state.document.open_documents.len() - 1
        }
    }

    fn activate_demo_preview(&mut self, idx: usize) {
        self.state.document.active_doc_idx = Some(idx);
        let active_path = self.state.document.open_documents[idx].path.clone();
        let src = self.state.document.open_documents[idx].buffer.clone();
        let concurrency = self
            .state
            .config
            .settings
            .settings()
            .performance
            .resolved_diagram_concurrency();
        self.full_refresh_preview(&active_path, &src, false, concurrency);
    }

    pub(super) fn open_special_virtual_asset(&mut self, asset: super::demo_bundle::DemoAsset) {
        let path = PathBuf::from(asset.virtual_path);
        let idx = self.open_embedded_demo_asset(asset, &path);
        self.activate_demo_preview(idx);
    }

    pub(super) fn open_demo_group(&mut self, demo_assets: Vec<super::demo_bundle::DemoAsset>) {
        let demo_group_id = self.ensure_demo_group();
        let mut first_opened_idx = None;
        for asset in demo_assets {
            let path = PathBuf::from(asset.virtual_path);
            let virtual_path = asset.virtual_path;
            let idx = self.open_embedded_demo_asset(asset, &path);
            self.register_demo_asset(&path, virtual_path, &demo_group_id);
            first_opened_idx.get_or_insert(idx);
        }
        if let Some(idx) = first_opened_idx {
            self.activate_demo_preview(idx);
        }
    }

    fn ensure_demo_group(&mut self) -> String {
        const DEMO_GROUP_ID: &str = "demo";
        if !self
            .state
            .document
            .tab_groups
            .iter()
            .any(|group| group.id == DEMO_GROUP_ID)
        {
            self.state
                .document
                .tab_groups
                .push(crate::state::document::TabGroup {
                    id: DEMO_GROUP_ID.to_owned(),
                    name: "Demo".to_owned(),
                    color_hex: "#808080".to_owned(),
                    collapsed: false,
                    members: Vec::new(),
                });
        }
        DEMO_GROUP_ID.to_owned()
    }

    fn register_demo_asset(&mut self, path: &Path, virtual_path: &str, group_id: &str) {
        if virtual_path.ends_with("lint-fix.md") {
            self.state
                .document
                .tab_view_modes
                .push(crate::state::document::TabViewMode {
                    path: path.to_path_buf(),
                    mode: crate::state::document::ViewMode::CodeOnly,
                });
        }

        let path_str = path.to_string_lossy().to_string();
        if let Some(group) = self
            .state
            .document
            .tab_groups
            .iter_mut()
            .find(|group| group.id == group_id)
            && !group.members.contains(&path_str)
        {
            group.members.push(path_str);
        }
    }
}
