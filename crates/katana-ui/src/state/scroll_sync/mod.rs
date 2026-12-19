pub mod types;
pub use types::*;

pub const ECHO_PIXEL_EPSILON: f32 = 2.0;
const DEGENERATE_EPSILON: f32 = 1e-4;
pub const HEADING_SNAP_THRESHOLD: f32 = 20.0;

impl ScrollMapper {
    pub fn build(editor_max: f32, preview_max: f32, anchors: &[(f32, f32)]) -> Self {
        let mut points = Self::anchor_points(anchors);
        Self::append_eof(&mut points, editor_max, preview_max);
        Self {
            points,
            editor_content_max: editor_max,
            preview_content_max: preview_max,
        }
    }

    fn anchor_points(anchors: &[(f32, f32)]) -> Vec<MapPoint> {
        let mut sorted_anchors: Vec<_> = anchors.to_vec();
        /* WHY: Sort by editor anchor y to build a monotonic mapping table. */
        sorted_anchors.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap());

        let mut points = Vec::with_capacity(sorted_anchors.len() + 2);
        points.push(MapPoint {
            editor_y: 0.0,
            preview_y: 0.0,
        });

        for (editor_y, preview_y) in sorted_anchors {
            /* WHY: Only push if strictly monotonic to avoid degenerate linear segments */
            if points.last().is_some_and(|last| {
                editor_y > last.editor_y + DEGENERATE_EPSILON
                    && preview_y > last.preview_y + DEGENERATE_EPSILON
            }) {
                points.push(MapPoint {
                    editor_y,
                    preview_y,
                });
            }
        }

        points
    }
    fn append_eof(points: &mut Vec<MapPoint>, editor_max: f32, preview_max: f32) {
        /* WHY: Always record a point at exactly EOF to ensure final coverage. */
        /* WHY: If both content are significantly longer than a single window height, */
        /* WHY: we map their respective bottom-most scroll limits together.            */
        let eof_editor = editor_max;
        let eof_preview = preview_max;

        if points.last().is_some_and(|last| {
            (last.editor_y - eof_editor).abs() > DEGENERATE_EPSILON
                || (last.preview_y - eof_preview).abs() > DEGENERATE_EPSILON
        }) {
            /* WHY: If EOF is strictly after the last anchor, add a segment to it */
            let last = points.last().unwrap();
            if eof_editor > last.editor_y && eof_preview > last.preview_y {
                points.push(MapPoint {
                    editor_y: eof_editor,
                    preview_y: eof_preview,
                });
            } else {
                /* WHY: If the last anchor was already at or near EOF, force the last point to exactly EOF */
                let last_mut = points.last_mut().unwrap();
                last_mut.editor_y = eof_editor;
                last_mut.preview_y = eof_preview;
            }
        }
    }
    #[rustfmt::skip]
    pub fn editor_to_logical(&self, y: f32) -> LogicalPosition { self.to_logical(y, |p| p.editor_y) }
    #[rustfmt::skip]
    pub fn preview_to_logical(&self, y: f32) -> LogicalPosition { self.to_logical(y, |p| p.preview_y) }
    #[rustfmt::skip]
    pub fn logical_to_editor(&self, p: LogicalPosition) -> f32 { self.eval_logical_to_offset(p, |p| p.editor_y) }
    #[rustfmt::skip]
    pub fn logical_to_preview(&self, p: LogicalPosition) -> f32 { self.eval_logical_to_offset(p, |p| p.preview_y) }
    #[rustfmt::skip]
    pub fn snap_to_heading_editor(&self, y: f32) -> f32 { self.snap_to_nearest(y, |p| p.editor_y) }
    #[rustfmt::skip]
    pub fn snap_to_heading_preview(&self, y: f32) -> f32 { self.snap_to_nearest(y, |p| p.preview_y) }

    pub fn editor_ghost_space(&self) -> f32 {
        if self.points.is_empty() {
            return 0.0;
        }
        let last = self.points.last().unwrap();
        (last.editor_y - self.editor_content_max).max(0.0)
    }

    pub fn preview_ghost_space(&self) -> f32 {
        if self.points.is_empty() {
            return 0.0;
        }
        let last = self.points.last().unwrap();
        (last.preview_y - self.preview_content_max).max(0.0)
    }

    fn snap_to_nearest(&self, offset: f32, get: impl Fn(&MapPoint) -> f32) -> f32 {
        /* WHY: Skip origin (index 0) and EOF (last) — they are synthetic anchors, */
        /* WHY: not real heading positions. Only snap to actual heading anchors.    */
        let len = self.points.len();
        if len <= 2 {
            return offset;
        }
        for pt in &self.points[1..len - 1] {
            let anchor = get(pt);
            if (offset - anchor).abs() <= HEADING_SNAP_THRESHOLD {
                return anchor;
            }
        }
        offset
    }

    fn to_logical(&self, y: f32, get: impl Fn(&MapPoint) -> f32) -> LogicalPosition {
        if self.points.len() < 2 {
            return LogicalPosition::default();
        }

        for i in 0..self.points.len() - 1 {
            let p1 = get(&self.points[i]);
            let p2 = get(&self.points[i + 1]);

            if y >= p1 && y <= p2 {
                let range = p2 - p1;
                let progress = if range > DEGENERATE_EPSILON {
                    (y - p1) / range
                } else {
                    0.0
                };
                return LogicalPosition {
                    segment_index: i,
                    progress,
                };
            }
        }

        self.outside_segments(y, get(self.points.last().unwrap()))
    }
    fn outside_segments(&self, y: f32, last: f32) -> LogicalPosition {
        if y > last {
            LogicalPosition {
                segment_index: self.points.len() - 2,
                progress: 1.0,
            }
        } else {
            LogicalPosition::default()
        }
    }

    fn eval_logical_to_offset(&self, p: LogicalPosition, get: impl Fn(&MapPoint) -> f32) -> f32 {
        if p.segment_index + 1 >= self.points.len() {
            return p.progress;
        }
        let p1 = get(&self.points[p.segment_index]);
        let p2 = get(&self.points[p.segment_index + 1]);
        p1 + (p2 - p1) * p.progress
    }
}

#[cfg(test)]
mod tests;
