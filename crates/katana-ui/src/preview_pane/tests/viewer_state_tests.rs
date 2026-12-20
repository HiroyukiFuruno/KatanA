use super::*;
#[test]
fn viewer_state_default_is_zoom_1_pan_zero() {
    let state = ViewerState::default();
    assert_eq!(state.zoom, 1.0);
    assert_eq!(state.pan, egui::Vec2::ZERO);
}

#[test]
fn viewer_state_zoom_in_increases_by_step() {
    let mut state = ViewerState::default();
    state.zoom_in();
    assert_eq!(state.zoom, 1.25);
}

#[test]
fn viewer_state_zoom_out_decreases_by_step() {
    let mut state = ViewerState::default();
    state.zoom_out();
    assert_eq!(state.zoom, 0.75);
}

#[test]
fn viewer_state_zoom_in_clamps_at_max() {
    let mut state = ViewerState::default();
    for _ in 0..20 {
        state.zoom_in();
    }
    assert_eq!(state.zoom, 4.0);
}

#[test]
fn viewer_state_zoom_out_clamps_at_min() {
    let mut state = ViewerState::default();
    for _ in 0..20 {
        state.zoom_out();
    }
    assert_eq!(state.zoom, 0.25);
}

#[test]
fn viewer_state_pan_up() {
    let mut state = ViewerState::default();
    state.pan_up();
    assert_eq!(state.pan, egui::vec2(0.0, -50.0));
}

#[test]
fn viewer_state_pan_down() {
    let mut state = ViewerState::default();
    state.pan_down();
    assert_eq!(state.pan, egui::vec2(0.0, 50.0));
}

#[test]
fn viewer_state_pan_left() {
    let mut state = ViewerState::default();
    state.pan_left();
    assert_eq!(state.pan, egui::vec2(-50.0, 0.0));
}

#[test]
fn viewer_state_pan_right() {
    let mut state = ViewerState::default();
    state.pan_right();
    assert_eq!(state.pan, egui::vec2(50.0, 0.0));
}

#[test]
fn viewer_state_pan_by_accumulates() {
    let mut state = ViewerState::default();
    state.pan_by(egui::vec2(10.0, 20.0));
    state.pan_by(egui::vec2(5.0, -10.0));
    assert_eq!(state.pan, egui::vec2(15.0, 10.0));
}

#[test]
fn viewer_state_reset_restores_defaults() {
    let mut state = ViewerState::default();
    state.zoom_in();
    state.zoom_in();
    state.pan_right();
    state.pan_down();
    state.reset();
    assert_eq!(state, ViewerState::default());
}
