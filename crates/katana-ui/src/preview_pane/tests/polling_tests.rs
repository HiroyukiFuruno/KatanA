use super::*;
#[test]
fn poll_renders_receives_background_result_and_updates_section() {
    use std::sync::mpsc;
    let mut pane = PreviewPane::default();

    pane.sections = vec![RenderedSection::Pending {
        kind: "DrawIo".to_string(),
        source: "src".to_string(),
        source_lines: 0,
    }];

    pane.section_lifecycle.push(SectionLifecycle::default());

    let (tx, rx) = mpsc::channel();
    pane.render_rx = Some(rx);

    tx.send(RenderMessage::Section {
        generation: pane.session_generation,
        ordinal: 0,
        section: RenderedSection::Markdown("# Result".to_string(), 1),
    })
    .unwrap();
    drop(tx);

    let ctx = egui::Context::default();
    pane.poll_renders(&ctx);

    assert_variant!(pane.sections[0], RenderedSection::Markdown(_, 1));
    assert!(pane.section_lifecycle[0].is_loaded);
    assert!(pane.render_rx.is_none());
}

#[test]
fn poll_renders_drops_stale_generation_result() {
    use std::sync::mpsc;
    let mut pane = PreviewPane::default();

    pane.session_generation = 2;

    pane.sections = vec![RenderedSection::Pending {
        kind: "DrawIo".to_string(),
        source: "src".to_string(),
        source_lines: 0,
    }];
    pane.section_lifecycle.push(SectionLifecycle::default());

    let (tx, rx) = mpsc::channel();
    pane.render_rx = Some(rx);

    tx.send(RenderMessage::Section {
        generation: 1, // Stale generation
        ordinal: 0,
        section: RenderedSection::Markdown("# Result".to_string(), 1),
    })
    .unwrap();
    let ctx = egui::Context::default();
    pane.poll_renders(&ctx);

    assert_variant!(pane.sections[0], RenderedSection::Pending { .. });
    assert!(!pane.section_lifecycle[0].is_loaded);
    assert!(pane.render_rx.is_some());
}

#[test]
fn poll_renders_disconnected_marks_pending_as_error() {
    use std::sync::mpsc;
    let mut pane = PreviewPane::default();

    pane.sections = vec![RenderedSection::Pending {
        kind: "Mermaid".to_string(),
        source: "graph TD; A-->B".to_string(),
        source_lines: 3,
    }];

    let (tx, rx) = mpsc::channel::<RenderMessage>();
    pane.render_rx = Some(rx);
    drop(tx);

    let ctx = egui::Context::default();
    pane.poll_renders(&ctx);

    assert_variant!(pane.sections[0], RenderedSection::Error { .. });
    assert!(pane.render_rx.is_none());
}

#[test]
fn wait_for_renders_blocks_until_all_rendered() {
    use std::sync::mpsc;
    let mut pane = PreviewPane::default();

    pane.sections = vec![RenderedSection::Pending {
        kind: "DrawIo".to_string(),
        source: "src".to_string(),
        source_lines: 0,
    }];

    pane.section_lifecycle.push(SectionLifecycle::default());

    let (tx, rx) = mpsc::channel();
    pane.render_rx = Some(rx);

    let current_generation = pane.session_generation;
    std::thread::spawn(move || {
        std::thread::sleep(std::time::Duration::from_millis(10));
        let _ = tx.send(RenderMessage::Section {
            generation: current_generation,
            ordinal: 0,
            section: RenderedSection::Markdown("# Done".to_string(), 1),
        });
    });

    pane.wait_for_renders();

    assert!(pane.render_rx.is_none());
    assert_variant!(pane.sections[0], RenderedSection::Markdown(_, _));
}

#[test]
fn wait_for_renders_disconnected_marks_pending_as_error() {
    use std::sync::mpsc;
    let mut pane = PreviewPane::default();

    pane.sections = vec![RenderedSection::Pending {
        kind: "Mermaid".to_string(),
        source: "graph TD; A-->B".to_string(),
        source_lines: 3,
    }];

    let (tx, rx) = mpsc::channel::<RenderMessage>();
    pane.render_rx = Some(rx);
    drop(tx);

    pane.wait_for_renders();

    assert!(pane.render_rx.is_none());
    assert_variant!(pane.sections[0], RenderedSection::Error { .. });
}

#[test]
fn poll_renders_without_rx_does_nothing() {
    let mut pane = PreviewPane::default();
    let ctx = egui::Context::default();
    pane.poll_renders(&ctx);
    assert!(pane.render_rx.is_none());
}

#[test]
fn test_coverage_gap_filler_render_message_processing() {
    let mut pane = PreviewPane::default();
    let (tx, rx) = std::sync::mpsc::channel();
    pane.render_rx = Some(rx);

    tx.send(RenderMessage::ReduceConcurrency).unwrap();
    let ctx = egui::Context::default();
    pane.poll_renders(&ctx);
    assert!(pane.concurrency_reduction_requested);

    pane.concurrency_reduction_requested = false;
    let (tx, rx) = std::sync::mpsc::channel();
    pane.render_rx = Some(rx);
    tx.send(RenderMessage::ReduceConcurrency).unwrap();
    pane.wait_for_renders();
    assert!(pane.concurrency_reduction_requested);
}
