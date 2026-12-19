use super::*;
#[test]
fn horizontal_split_width_stays_stable_across_initial_frames() {
    let ctx = test_context();
    let active = PathBuf::from("/tmp/active.md");
    let mut app = app_with_preview_doc(&active, "# Title\n\nBody");
    let first_rect = render_horizontal_split_frame(&ctx, &mut app, &active).outer_rect;
    let second_rect = render_horizontal_split_frame(&ctx, &mut app, &active).outer_rect;

    assert!(
        first_rect.width() >= 500.0 && first_rect.width() <= 650.0,
        "first frame must stay in a sane width range, got {}",
        first_rect.width()
    );
    assert!(
        (second_rect.width() - first_rect.width()).abs() <= 40.0,
        "horizontal split width must remain stable across frames, first={} second={}",
        first_rect.width(),
        second_rect.width()
    );
}

#[test]
fn horizontal_split_width_stays_stable_with_readme_like_preview_content() {
    let ctx = test_context();
    let active = PathBuf::from("/tmp/readme.md");
    let markdown = concat!(
        "# KatanA Desktop\n\n",
        "> Note: On macOS Sequoia (15.x), Gatekeeper requires this command for apps not notarized with Apple.\n",
        "> Alternatively, go to System Settings -> Privacy & Security -> \"Open Anyway\" after the first launch attempt.\n\n",
        "Current Status\n\n",
        "KatanA Desktop is under active development. See the Releases page for the latest version and changelog.\n"
    );
    let mut app = app_with_preview_doc(&active, markdown);
    let first_rect = render_horizontal_split_frame(&ctx, &mut app, &active).outer_rect;
    let second_rect = render_horizontal_split_frame(&ctx, &mut app, &active).outer_rect;

    assert!(
        first_rect.width() >= 500.0 && first_rect.width() <= 650.0,
        "first frame must stay in a sane width range, got {}",
        first_rect.width()
    );
    assert!(
        (second_rect.width() - first_rect.width()).abs() <= 40.0,
        "horizontal split width must remain stable with README-like preview content, first={} second={}",
        first_rect.width(),
        second_rect.width()
    );
}

#[test]
fn horizontal_split_width_stays_stable_with_changelog_like_list_content() {
    let ctx = test_context();
    let active = PathBuf::from("/tmp/changelog.md");
    let markdown = concat!(
        "## Fixes\n\n",
        "- Dark theme DrawIO contrast fix using `drawio_label_color`\n",
        "- Fixed Mermaid.js asset lookup when launched from `.dmg/.app`\n",
        "- Stabilized i18n tests under parallel execution\n\n",
        "## Improvements\n\n",
        "- Added cached Mermaid.js renderer asset updates\n",
        "- Extracted `CHANNEL_MAX`, `LUMA_R/G/B`, and `RENDER_POLL_INTERVAL_MS`\n"
    );
    let mut app = app_with_preview_doc(&active, markdown);
    let first_rect = render_horizontal_split_frame(&ctx, &mut app, &active).outer_rect;
    let second_rect = render_horizontal_split_frame(&ctx, &mut app, &active).outer_rect;

    assert!(
        first_rect.width() >= 500.0 && first_rect.width() <= 650.0,
        "first frame must stay in a sane width range, got {}",
        first_rect.width()
    );
    assert!(
        (second_rect.width() - first_rect.width()).abs() <= 40.0,
        "horizontal split width must remain stable with changelog-like list content, first={} second={}",
        first_rect.width(),
        second_rect.width()
    );
}
