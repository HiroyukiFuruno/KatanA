use crate::Violation;
use std::path::{Path, PathBuf};

#[cfg(test)]
mod tests;

struct SourceFile {
    path: PathBuf,
    content: String,
}

pub(super) struct ForegroundSurfaceSources(Vec<SourceFile>);

const SHELL_PATH: &str = "crates/katana-ui/src/shell/mod.rs";
const SHELL_UI_PATH: &str = "crates/katana-ui/src/shell_ui/mod.rs";
const CENTRAL_CONTENT_PATH: &str = "crates/katana-ui/src/views/app_frame/central_content.rs";
const SLIDESHOW_SETTINGS_PATH: &str = "crates/katana-ui/src/preview_pane/slideshow/settings.rs";
const SLIDESHOW_MODAL_PATH: &str = "crates/katana-ui/src/preview_pane/slideshow/modal.rs";
const MODAL_WIDGET_PATH: &str = "crates/katana-ui/src/widgets/modal/ui.rs";

const SOURCE_PATHS: &[&str] = &[
    SHELL_PATH,
    SHELL_UI_PATH,
    CENTRAL_CONTENT_PATH,
    SLIDESHOW_MODAL_PATH,
    SLIDESHOW_SETTINGS_PATH,
    MODAL_WIDGET_PATH,
];

pub(super) struct ForegroundSurfaceContractOps;

impl ForegroundSurfaceContractOps {
    pub(super) fn load(workspace_root: &Path) -> Option<ForegroundSurfaceSources> {
        SOURCE_PATHS
            .iter()
            .map(|relative_path| Self::read(workspace_root, relative_path))
            .collect::<Option<Vec<_>>>()
            .map(ForegroundSurfaceSources)
    }

    pub(super) fn lint(sources: &ForegroundSurfaceSources) -> Vec<Violation> {
        let mut violations = Vec::new();
        for requirement in REQUIREMENTS {
            let source = sources
                .0
                .iter()
                .find(|source| source.path.ends_with(requirement.source_path))
                .expect("foreground surface contract source must be listed");
            if !source.content.contains(requirement.token) {
                violations.push(Violation {
                    file: source.path.clone(),
                    line: 1,
                    column: 1,
                    message: requirement.message.to_string(),
                });
            }
        }
        violations
    }

    fn read(workspace_root: &Path, relative_path: &str) -> Option<SourceFile> {
        let path = workspace_root.join(relative_path);
        Some(SourceFile {
            content: std::fs::read_to_string(&path).ok()?,
            path,
        })
    }
}

struct Requirement {
    source_path: &'static str,
    token: &'static str,
    message: &'static str,
}

const REQUIREMENTS: &[Requirement] = &[
    Requirement {
        source_path: SHELL_PATH,
        token: "show_slideshow",
        message: "Foreground surface detection must include slideshow mode.",
    },
    Requirement {
        source_path: SHELL_PATH,
        token: "any_popup_open",
        message: "Foreground surface detection must include egui popup/context-menu state.",
    },
    Requirement {
        source_path: SHELL_PATH,
        token: "move_modal",
        message: "Foreground surface detection must include move modal state.",
    },
    Requirement {
        source_path: SHELL_UI_PATH,
        token: "InteractionFacade::begin_frame",
        message: "InteractionFacade must refresh global hover blockers at the beginning of each frame.",
    },
    Requirement {
        source_path: CENTRAL_CONTENT_PATH,
        token: "layout.show_slideshow",
        message: "Preview side panels must not render while slideshow mode is active.",
    },
    Requirement {
        source_path: SLIDESHOW_MODAL_PATH,
        token: "click_and_drag",
        message: "Slideshow overlay blocker must consume pointer events.",
    },
    Requirement {
        source_path: SLIDESHOW_SETTINGS_PATH,
        token: "InteractionFacade::consume_rect",
        message: "Slideshow settings sidebar must use InteractionFacade to consume pointer events over the panel and tab.",
    },
    Requirement {
        source_path: SLIDESHOW_MODAL_PATH,
        token: "InteractionFacade::scope",
        message: "Slideshow content must be rendered through InteractionFacade.",
    },
    Requirement {
        source_path: MODAL_WIDGET_PATH,
        token: "InteractionFacade::register_hover_blocker",
        message: "Katana Modal must register its window rect with InteractionFacade.",
    },
];
