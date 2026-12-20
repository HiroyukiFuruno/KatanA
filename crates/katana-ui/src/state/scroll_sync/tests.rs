use super::*;

#[test]
fn test_editor_to_logical() {
    let anchors = vec![(100.0, 200.0)];
    let mapper = ScrollMapper::build(1000.0, 1000.0, &anchors);

    let p = mapper.editor_to_logical(50.0);
    assert_eq!(p.segment_index, 0);
    assert_eq!(p.progress, 0.5);

    let p2 = mapper.editor_to_logical(550.0);
    assert_eq!(p2.segment_index, 1);
    assert_eq!(p2.progress, 0.5);
}

#[test]
fn test_preview_to_logical() {
    let anchors = vec![(100.0, 200.0)];
    let mapper = ScrollMapper::build(1000.0, 1000.0, &anchors);

    let p = mapper.preview_to_logical(100.0);
    assert_eq!(p.segment_index, 0);
    assert_eq!(p.progress, 0.5);

    let p2 = mapper.preview_to_logical(600.0);
    assert_eq!(p2.segment_index, 1);
    assert_eq!(p2.progress, 0.5);
}

#[test]
fn test_roundtrip_stability() {
    let anchors = vec![(100.0, 250.0), (300.0, 450.0)];
    let mapper = ScrollMapper::build(1000.0, 1000.0, &anchors);

    for y in (0..1000).step_by(10) {
        let y = y as f32;
        let logical_p = mapper.editor_to_logical(y);
        let back_y = mapper.logical_to_editor(logical_p);
        assert!((y - back_y).abs() < 1e-4, "Editor drift at {}", y);

        let preview_y = mapper.logical_to_preview(logical_p);
        let logical_back = mapper.preview_to_logical(preview_y);
        assert_eq!(
            logical_p.segment_index, logical_back.segment_index,
            "Segment mismatch at {}",
            y
        );
        assert!(
            (logical_p.progress - logical_back.progress).abs() < 1e-6,
            "Progress drift at {}",
            y
        );
    }
}

#[test]
fn mapper_tail_segment_reaches_eof() {
    let anchors = vec![(800.0, 600.0)];
    let mapper = ScrollMapper::build(1000.0, 1000.0, &anchors);

    assert_eq!(mapper.points.len(), 3);
    assert_eq!(
        mapper.points[2],
        MapPoint {
            editor_y: 1000.0,
            preview_y: 1000.0
        }
    );

    let p = mapper.editor_to_logical(1000.0);
    assert_eq!(p.segment_index, 1);
    assert_eq!(p.progress, 1.0);
    assert_eq!(mapper.logical_to_preview(p), 1000.0);
}

#[test]
fn mapper_no_headings_full_range() {
    let mapper = ScrollMapper::build(1000.0, 2000.0, &[]);
    assert_eq!(mapper.points.len(), 2);
    assert_eq!(
        mapper.points[0],
        MapPoint {
            editor_y: 0.0,
            preview_y: 0.0
        }
    );
    assert_eq!(
        mapper.points[1],
        MapPoint {
            editor_y: 1000.0,
            preview_y: 2000.0
        }
    );

    let p = mapper.editor_to_logical(500.0);
    assert_eq!(p.progress, 0.5);
    assert_eq!(mapper.logical_to_preview(p), 1000.0);
}

#[test]
fn mapper_skips_non_monotonic_segments() {
    let anchors = vec![(100.0, 200.0), (105.0, 195.0), (110.0, 210.0)];
    let mapper = ScrollMapper::build(1000.0, 1000.0, &anchors);

    assert_eq!(
        mapper.points[0],
        MapPoint {
            editor_y: 0.0,
            preview_y: 0.0
        }
    );
    assert_eq!(
        mapper.points[1],
        MapPoint {
            editor_y: 100.0,
            preview_y: 200.0
        }
    );
    /* WHY: (105, 195) is non-monotonic relative to (100, 200) for preview_y, so it should be skipped. */
    assert_eq!(
        mapper.points[2],
        MapPoint {
            editor_y: 110.0,
            preview_y: 210.0
        }
    );
}

#[test]
fn snap_to_heading_within_threshold() {
    let anchors = vec![(100.0, 200.0)];
    let mapper = ScrollMapper::build(1000.0, 1000.0, &anchors);

    assert_eq!(mapper.snap_to_heading_editor(105.0), 100.0);
    assert_eq!(mapper.snap_to_heading_preview(195.0), 200.0);
}

#[test]
fn snap_to_heading_beyond_threshold() {
    let anchors = vec![(100.0, 200.0)];
    let mapper = ScrollMapper::build(1000.0, 1000.0, &anchors);

    assert_eq!(mapper.snap_to_heading_editor(150.0), 150.0);
    assert_eq!(mapper.snap_to_heading_preview(250.0), 250.0);
}

#[test]
fn snap_no_headings_passthrough() {
    let mapper = ScrollMapper::build(1000.0, 1000.0, &[]);
    assert_eq!(mapper.snap_to_heading_editor(100.0), 100.0);
}

#[test]
fn echo_suppression_within_epsilon() {
    let echo = SyncEcho { offset_y: 100.0 };
    assert!(echo.is_echo(101.5));
    assert!(echo.is_echo(98.5));
}

#[test]
fn echo_suppression_new_user_scroll() {
    let echo = SyncEcho { offset_y: 100.0 };
    assert!(!echo.is_echo(105.0));
}
