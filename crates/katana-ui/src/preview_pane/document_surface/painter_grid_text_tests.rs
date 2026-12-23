use eframe::egui;
use katana_document_viewer::{DocumentGridHorizontalAlignment, DocumentGridVerticalAlignment};

use super::super::painter_tests::{grid_cell, grid_surface};

const TEXT_RECT_WIDTH: f32 = 140.0;
const TEXT_RECT_HEIGHT: f32 = 40.0;
const TOO_SMALL_RECT_WIDTH: f32 = 8.0;
const TOO_SMALL_RECT_HEIGHT: f32 = 4.0;

include!("painter_grid_alignment_tests.rs");
include!("painter_grid_edge_tests.rs");
