#[test]
#[cfg(target_os = "macos")]
fn test_font_jitter_1_app_title() {
    assert_font_jitter("App Title", 20.0);
}

#[test]
#[cfg(target_os = "macos")]
fn test_font_jitter_2_workspace_dir() {
    assert_font_jitter("Workspace Dir", 14.0);
}

#[test]
#[cfg(target_os = "macos")]
fn test_font_jitter_3_workspace_file() {
    assert_font_jitter("Workspace File", 14.0);
}

#[test]
#[cfg(target_os = "macos")]
fn test_font_jitter_4_toc_heading() {
    assert_font_jitter("TOC Heading", 14.0);
}
