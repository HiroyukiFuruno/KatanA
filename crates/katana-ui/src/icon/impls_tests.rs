use super::Icon;

const COLOR_CASES: &[(&[Icon], &str, &str)] = &[
    (
        &[
            Icon::Error,
            Icon::Remove,
            Icon::Minus,
            Icon::Close,
            Icon::CloseModal,
        ],
        "#FF6B6B",
        "#DC3545",
    ),
    (
        &[
            Icon::Warning,
            Icon::FolderOpen,
            Icon::FolderClosed,
            Icon::FolderPlus,
        ],
        "#FFD166",
        "#FFC107",
    ),
    (
        &[Icon::Success, Icon::Plus, Icon::FilePlus],
        "#06D6A0",
        "#198754",
    ),
    (
        &[Icon::Info, Icon::Document, Icon::Markdown, Icon::Explorer],
        "#118AB2",
        "#0D6EFD",
    ),
];

#[test]
fn vendor_colors_preserve_all_categories_and_themes() {
    for (icons, dark, light) in COLOR_CASES {
        for icon in *icons {
            assert_eq!(
                icon.vendor_default_color("external", true),
                egui::Color32::from_hex(dark).ok()
            );
            assert_eq!(
                icon.vendor_default_color("external", false),
                egui::Color32::from_hex(light).ok()
            );
            assert_eq!(icon.vendor_default_color("katana", true), None);
            assert_eq!(icon.vendor_default_color("", false), None);
        }
    }
    assert_eq!(Icon::Recent.vendor_default_color("external", true), None);
}
