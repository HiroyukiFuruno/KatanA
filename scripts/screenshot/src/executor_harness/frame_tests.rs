use super::{
    HtmlBrowserFrameIdentity, assert_first_frame_latency, click_staging_position,
    document_failure_advanced, find_workspace_file, html_browser_frame_advanced,
    normalize_relative_path, opened_url_frame_ready, physical_png_bounds, scroll_delta,
};
use crate::capture::PngBounds;
use crate::request::ScrollDirection;
use katana_core::workspace::TreeEntry;
use std::{
    path::{Path, PathBuf},
    time::Duration,
};

#[test]
fn open_file_prefers_workspace_relative_path_over_basename_match() {
    let root = Path::new("/tmp/workspace");
    let tree = vec![
        TreeEntry::Directory {
            path: root.join("openspec"),
            children: vec![TreeEntry::File {
                path: root.join("openspec/README.md"),
            }],
        },
        TreeEntry::File {
            path: root.join("README.md"),
        },
    ];

    let resolved = find_workspace_file(&tree, Some(root), "README.md");

    assert_eq!(resolved, Some(root.join("README.md")));
}

#[test]
fn open_file_supports_nested_relative_paths() {
    let root = Path::new("/tmp/workspace");
    let tree = vec![TreeEntry::Directory {
        path: root.join("openspec"),
        children: vec![TreeEntry::File {
            path: root.join("openspec/README.md"),
        }],
    }];

    let resolved = find_workspace_file(&tree, Some(root), "openspec/README.md");

    assert_eq!(resolved, Some(root.join("openspec/README.md")));
}

#[test]
fn browser_frame_wait_requires_a_new_document_or_generation() {
    let previous = HtmlBrowserFrameIdentity {
        document_path: PathBuf::from("/tmp/first.html"),
        origin: "file:///tmp/first.html".to_string(),
        generation: 1,
    };
    let advanced = HtmlBrowserFrameIdentity {
        generation: 2,
        ..previous.clone()
    };
    let different_document = HtmlBrowserFrameIdentity {
        document_path: PathBuf::from("/tmp/second.html"),
        origin: "file:///tmp/second.html".to_string(),
        generation: 1,
    };

    assert!(html_browser_frame_advanced(None, Some(&previous)));
    assert!(!html_browser_frame_advanced(
        Some(&previous),
        Some(&previous)
    ));
    assert!(html_browser_frame_advanced(
        Some(&previous),
        Some(&advanced)
    ));
    assert!(html_browser_frame_advanced(
        Some(&previous),
        Some(&different_document)
    ));
    assert!(!html_browser_frame_advanced(Some(&previous), None));
}

#[test]
fn document_frame_wait_ignores_only_the_previous_failure() {
    assert!(!document_failure_advanced(None, None));
    assert!(!document_failure_advanced(Some("old"), Some("old")));
    assert!(document_failure_advanced(None, Some("new")));
    assert!(document_failure_advanced(Some("old"), Some("new")));
}

#[test]
fn opened_url_frame_accepts_a_final_redirect_origin_only_after_loading() {
    let previous = HtmlBrowserFrameIdentity {
        document_path: PathBuf::from("Katana://URL/start.html"),
        origin: "https://example.test/start".to_string(),
        generation: 3,
    };
    let redirected = HtmlBrowserFrameIdentity {
        document_path: PathBuf::from("Katana://URL/final.html"),
        origin: "https://example.test/final".to_string(),
        generation: 1,
    };
    let animated_previous = HtmlBrowserFrameIdentity {
        generation: 4,
        ..previous.clone()
    };

    assert!(!opened_url_frame_ready(
        Some(&previous),
        Some(&animated_previous),
        true,
        "https://example.test/start"
    ));
    assert!(!opened_url_frame_ready(
        Some(&previous),
        Some(&redirected),
        false,
        "https://example.test/start"
    ));
    assert!(opened_url_frame_ready(
        Some(&previous),
        Some(&redirected),
        false,
        "https://example.test/final"
    ));
}

#[test]
fn normalize_relative_path_collapses_dot_segments() {
    assert_eq!(
        normalize_relative_path(Path::new("./docs/../README.md")),
        PathBuf::from("README.md"),
    );
}
