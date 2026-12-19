/* WHY: Compile-time embedded demo assets.

All demo Markdown files from `assets/feature/` are embedded into the binary via `include_str!`.
This eliminates runtime filesystem dependency, making the demo work regardless of
the current working directory or installation method. */

/// A single embedded demo asset with metadata for locale resolution and display.
pub(super) struct DemoAsset {
    /// Virtual path displayed in the tab bar (e.g. "Katana://Demo/welcome.md").
    pub virtual_path: &'static str,
    /// The embedded file content with dynamic variables replaced.
    pub content: String,
    /// Whether this is a reference (read-only) document.
    pub is_reference: bool,
}

/* WHY: English Markdown assets */
const WELCOME_EN: &str = include_str!("../../../../../assets/feature/feature_walkthrough.md");
const RENDERING_FEATURES_EN: &str =
    include_str!("../../../../../assets/feature/rendering_features.md");

/* WHY: Japanese Markdown assets */
const WELCOME_JA: &str = include_str!("../../../../../assets/feature/feature_walkthrough.ja.md");
const RENDERING_FEATURES_JA: &str =
    include_str!("../../../../../assets/feature/rendering_features.ja.md");

/* WHY: Linter fix demo asset */
const LINT_FIX_DEMO_EN: &str = include_str!("../../../../../assets/feature/lint-fix.md");
const LINT_FIX_DEMO_JA: &str = include_str!("../../../../../assets/feature/lint-fix.ja.md");

/* WHY: Draw.io direct mount demo asset */
const DIRECT_AWS_DRAWIO: &str =
    include_str!("../../../../../assets/feature/katana-architecture.md");

/* WHY: Guide assets */
const GUIDE_JA: &str = include_str!("../../../resources/guide_ja.md");
const GUIDE_EN: &str = include_str!("../../../resources/guide_en.md");

/* WHY: App Welcome assets. */
const APP_WELCOME_JA: &str = include_str!("../../../resources/welcome_ja.md");
const APP_WELCOME_EN: &str = include_str!("../../../resources/welcome_en.md");

impl DemoAsset {
    fn reference(virtual_path: &'static str, content: &str) -> Self {
        Self {
            virtual_path,
            content: content.to_owned(),
            is_reference: true,
        }
    }
}

pub(super) fn resolve_single_asset(lang: &str, filename: &str) -> Option<DemoAsset> {
    let japanese = lang.starts_with("ja");
    let (path, content) = match filename {
        "welcome.md" => (
            "Katana://Welcome.md",
            if japanese {
                APP_WELCOME_JA
            } else {
                APP_WELCOME_EN
            },
        ),
        "guide.md" => (
            "Katana://Guide.md",
            if japanese { GUIDE_JA } else { GUIDE_EN },
        ),
        _ => return None,
    };
    Some(DemoAsset::reference(path, content))
}

/// Resolve the embedded demo bundle based on the current language.
///
/// Resolution rules:
/// - Only Markdown files are included (non-Markdown assets are excluded).
/// - Prefer Japanese variant when `lang == "ja"`, fall back to English.
/// - Welcome document is always returned first.
pub(super) fn resolve_demo_bundle(lang: &str) -> Vec<DemoAsset> {
    let (welcome, rendering, lint_fix) = if lang.starts_with("ja") {
        (WELCOME_JA, RENDERING_FEATURES_JA, LINT_FIX_DEMO_JA)
    } else {
        (WELCOME_EN, RENDERING_FEATURES_EN, LINT_FIX_DEMO_EN)
    };

    vec![
        DemoAsset::reference("Katana://Demo/feature_walkthrough.md", welcome),
        DemoAsset::reference("Katana://Demo/rendering_features.md", rendering),
        DemoAsset::reference("Katana://Demo/lint-fix.md", lint_fix),
        DemoAsset::reference("Katana://Demo/katana-architecture.md", DIRECT_AWS_DRAWIO),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolve_demo_bundle_returns_assets_en() {
        let bundle = resolve_demo_bundle("en");
        assert_eq!(bundle.len(), 4);
        assert!(bundle[0].virtual_path.contains("feature_walkthrough.md"));
        assert!(bundle[1].virtual_path.contains("rendering_features.md"));
        assert!(bundle[2].virtual_path.contains("lint-fix.md"));
        assert!(bundle[3].virtual_path.contains("katana-architecture.md"));
    }

    #[test]
    fn resolve_demo_bundle_returns_assets_ja() {
        let bundle = resolve_demo_bundle("ja");
        assert_eq!(bundle.len(), 4);
        assert!(bundle[0].virtual_path.contains("feature_walkthrough.md"));
        assert!(bundle[1].virtual_path.contains("rendering_features.md"));
        assert!(bundle[2].virtual_path.contains("lint-fix.md"));
        assert!(bundle[3].virtual_path.contains("katana-architecture.md"));
    }

    #[test]
    fn all_demo_assets_are_reference() {
        for asset in resolve_demo_bundle("en") {
            assert!(
                asset.is_reference,
                "{} should be reference",
                asset.virtual_path
            );
        }
    }

    #[test]
    fn welcome_is_always_first() {
        for lang in &["en", "ja", "zh-CN", "ko", "fr"] {
            let bundle = resolve_demo_bundle(lang);
            assert!(
                bundle[0].virtual_path.contains("feature_walkthrough"),
                "First asset for lang={lang} should be walkthrough, got: {}",
                bundle[0].virtual_path
            );
        }
    }

    #[test]
    fn virtual_paths_use_katana_prefix() {
        for asset in resolve_demo_bundle("en") {
            assert!(
                asset.virtual_path.starts_with("Katana://Demo/"),
                "Expected Katana://Demo/ prefix, got: {}",
                asset.virtual_path
            );
        }
    }

    #[test]
    fn embedded_content_is_not_empty() {
        for asset in resolve_demo_bundle("en") {
            assert!(
                !asset.content.is_empty(),
                "Content for {} should not be empty",
                asset.virtual_path
            );
        }
    }

    #[test]
    fn only_markdown_files_included() {
        for asset in resolve_demo_bundle("en") {
            assert!(
                asset.virtual_path.ends_with(".md"),
                "Only .md files should be in demo bundle, got: {}",
                asset.virtual_path
            );
        }
    }
}
