use gpui::{point, MouseDownEvent, MouseMoveEvent, MouseUpEvent,Point};

pub const MIN_ZOOM: f32 = 0.1;
pub const MAX_ZOOM: f32 = 10.0;

#[derive(Clone)]
pub struct CanvasData {
    pub zoom: f32,
    pub offset: Point<f32>,
    pub shapes: Vec<Shape>,
}

impl Default for CanvasData {
    fn default() -> Self {
        Self {
            zoom: 1.0,
            offset: Point::new(0.0, 0.0),
            shapes: vec![
                Shape::Rect {
                    origin: point(50.0, 50.0),
                    width: 140.0,
                    height: 90.0,
                },
                Shape::Line {
                    start: point(50.0, 180.0),
                    end: point(260.0, 240.0),
                },
                Shape::Freehand {
                    points: vec![
                        point(60.0, 280.0),
                        point(110.0, 260.0),
                        point(160.0, 310.0),
                        point(220.0, 285.0),
                    ],
                },
            ],
        }
    }
}

#[derive(Clone)]
pub enum Tool{
	Pan,
	DrawLine,
	Select,
	DrawRect,
	DrawCircle,
}

pub enum PointerEvent<'a> {
    Down(&'a MouseDownEvent),
    Move(&'a MouseMoveEvent),
    Up(&'a MouseUpEvent),
}

#[derive(Clone)]
pub enum Shape {
    Rect {
        origin: Point<f32>,
        width: f32,
        height: f32,
    },
    Circle {
        origin: Point<f32>,
        width: f32,
        height: f32,
    },
    Line {
        start: Point<f32>,
        end: Point<f32>,
    },
    Freehand {
        points: Vec<Point<f32>>,
    },
}

/// Returns `(top_left_origin, non_negative_width, non_negative_height)`.
pub fn normalize_rect(origin: Point<f32>, width: f32, height: f32) -> (Point<f32>, f32, f32) {
    let min_x = origin.x.min(origin.x + width);
    let min_y = origin.y.min(origin.y + height);
    (point(min_x, min_y), width.abs(), height.abs())
}

fn point_to_segment_distance(p: Point<f32>, a: Point<f32>, b: Point<f32>) -> f32 {
    let ab_x = b.x - a.x;
    let ab_y = b.y - a.y;
    let ab_len_sq = ab_x * ab_x + ab_y * ab_y;
    let t = if ab_len_sq <= f32::EPSILON {
        0.0
    } else {
        (((p.x - a.x) * ab_x + (p.y - a.y) * ab_y) / ab_len_sq).clamp(0.0, 1.0)
    };
    let proj_x = a.x + t * ab_x;
    let proj_y = a.y + t * ab_y;
    let dx = p.x - proj_x;
    let dy = p.y - proj_y;
    (dx * dx + dy * dy).sqrt()
}

impl Shape {
    /// Returns `true` if `world_point` hits this shape within `tolerance` world units.
    pub fn hit_test(&self, world_point: Point<f32>, tolerance: f32) -> bool {
        match self {
            Shape::Rect {
                origin,
                width,
                height,
            } => {
                let (top_left, w, h) = normalize_rect(*origin, *width, *height);
                world_point.x >= top_left.x
                    && world_point.x <= top_left.x + w
                    && world_point.y >= top_left.y
                    && world_point.y <= top_left.y + h
            }
            Shape::Circle {
                origin,
                width,
                height,
            } => {
                let (top_left, w, h) = normalize_rect(*origin, *width, *height);
                if w <= 0.0 || h <= 0.0 {
                    return false;
                }
                let rx = w * 0.5;
                let ry = h * 0.5;
                let nx = (world_point.x - (top_left.x + rx)) / rx;
                let ny = (world_point.y - (top_left.y + ry)) / ry;
                nx * nx + ny * ny <= 1.0
            }
            Shape::Line { start, end } => {
                point_to_segment_distance(world_point, *start, *end) <= tolerance
            }
            Shape::Freehand { points } => match points.as_slice() {
                [] => false,
                [only] => point_to_segment_distance(world_point, *only, *only) <= tolerance,
                _ => points
                    .windows(2)
                    .any(|seg| point_to_segment_distance(world_point, seg[0], seg[1]) <= tolerance),
            },
        }
    }

    /// Translates this shape by `delta` in world coordinates.
    pub fn translate(&mut self, delta: Point<f32>) {
        match self {
            Shape::Rect { origin, .. } | Shape::Circle { origin, .. } => {
                origin.x += delta.x;
                origin.y += delta.y;
            }
            Shape::Line { start, end } => {
                start.x += delta.x;
                start.y += delta.y;
                end.x += delta.x;
                end.y += delta.y;
            }
            Shape::Freehand { points } => {
                for p in points {
                    p.x += delta.x;
                    p.y += delta.y;
                }
            }
        }
    }
}

impl CanvasData {
    /// Returns the index of the topmost shape hit by `world_point`, scaling
    /// `screen_tolerance_px` into world units using the current zoom level.
    pub fn hit_test_shape(
        &self,
        world_point: Point<f32>,
        screen_tolerance_px: f32,
    ) -> Option<usize> {
        let tolerance = screen_tolerance_px / self.zoom;
        self.shapes
            .iter()
            .enumerate()
            .rev()
            .find(|(_, shape)| shape.hit_test(world_point, tolerance))
            .map(|(idx, _)| idx)
    }

    /// Convert a point from infinite canvas (world) coordinates to screen coordinates.
    pub fn world_to_screen(&self, world: Point<f32>) -> Point<f32> {
        point(
            (world.x * self.zoom) + self.offset.x,
            (world.y * self.zoom) + self.offset.y,
        )
    }

    /// Convert a point from screen coordinates back to infinite canvas (world) coordinates.
    pub fn screen_to_world(&self, screen: Point<f32>) -> Point<f32> {
        point(
            (screen.x - self.offset.x) / self.zoom,
            (screen.y - self.offset.y) / self.zoom,
        )
    }

    /// Shift the canvas viewport by the given screen-space delta.
    pub fn pan_by(&mut self, delta: Point<f32>) {
        self.offset.x += delta.x;
        self.offset.y += delta.y;
    }

    /// Zoom by `factor` while keeping the world point under `screen_anchor` fixed.
    /// Returns `true` if zoom changed, or `false` if it was already clamped at a limit.
    pub fn zoom_at(&mut self, screen_anchor: Point<f32>, factor: f32) -> bool {
        let new_zoom = (self.zoom * factor).clamp(MIN_ZOOM, MAX_ZOOM);
        if (new_zoom - self.zoom).abs() < f32::EPSILON {
            return false;
        }

        let world_anchor = self.screen_to_world(screen_anchor);
        self.offset.x = screen_anchor.x - (world_anchor.x * new_zoom);
        self.offset.y = screen_anchor.y - (world_anchor.y * new_zoom);
        self.zoom = new_zoom;
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn approx_eq(a: f32, b: f32) -> bool {
        (a - b).abs() < 1e-4
    }

    #[test]
    fn world_to_screen_and_screen_to_world_round_trip() {
        let data = CanvasData {
            zoom: 2.5,
            offset: point(-120.0, 45.0),
            shapes: Vec::new(),
        };
        let world = point(37.5, -18.25);

        let screen = data.world_to_screen(world);
        let back = data.screen_to_world(screen);

        assert!(approx_eq(back.x, world.x));
        assert!(approx_eq(back.y, world.y));
    }

    #[test]
    fn pan_by_shifts_offset_without_changing_zoom() {
        let mut data = CanvasData {
            zoom: 1.75,
            ..Default::default()
        };

        data.pan_by(point(30.0, -15.0));
        data.pan_by(point(-10.0, 25.0));

        assert_eq!(data.offset, point(20.0, 10.0));
        assert_eq!(data.zoom, 1.75);
    }

    #[test]
    fn zoom_at_pins_world_point_under_cursor() {
        let mut data = CanvasData {
            zoom: 1.5,
            offset: point(-80.0, 40.0),
            shapes: Vec::new(),
        };
        let cursor = point(300.0, 220.0);
        let world_before = data.screen_to_world(cursor);

        let changed = data.zoom_at(cursor, 1.1);
        let world_after = data.screen_to_world(cursor);

        assert!(changed);
        assert!(approx_eq(data.zoom, 1.65));
        assert!(approx_eq(world_before.x, world_after.x));
        assert!(approx_eq(world_before.y, world_after.y));
    }

    #[test]
    fn zoom_at_clamps_to_min_and_max_bounds() {
        let mut data = CanvasData::default();
        let cursor = point(100.0, 100.0);

        assert!(data.zoom_at(cursor, 1000.0));
        assert_eq!(data.zoom, MAX_ZOOM);

        assert!(data.zoom_at(cursor, 0.0001));
        assert_eq!(data.zoom, MIN_ZOOM);
    }

    #[test]
    fn zoom_at_at_bound_returns_false_without_drifting_offset() {
        let mut data = CanvasData {
            zoom: MAX_ZOOM,
            offset: point(12.0, 34.0),
            shapes: Vec::new(),
        };

        let changed = data.zoom_at(point(500.0, 300.0), 1.1);

        assert!(!changed);
        assert_eq!(data.zoom, MAX_ZOOM);
        assert_eq!(data.offset, point(12.0, 34.0));
    }

    #[test]
    fn hit_test_rect_inside_and_outside() {
        let rect = Shape::Rect {
            origin: point(50.0, 50.0),
            width: 100.0,
            height: 60.0,
        };
        assert!(rect.hit_test(point(75.0, 80.0), 0.0));
        assert!(rect.hit_test(point(50.0, 50.0), 0.0));
        assert!(!rect.hit_test(point(49.0, 80.0), 0.0));
        assert!(!rect.hit_test(point(151.0, 80.0), 0.0));

        // Negative width/height is normalized properly.
        let flipped = Shape::Rect {
            origin: point(150.0, 110.0),
            width: -100.0,
            height: -60.0,
        };
        assert!(flipped.hit_test(point(75.0, 80.0), 0.0));
        assert!(!flipped.hit_test(point(200.0, 80.0), 0.0));
    }

    #[test]
    fn normalize_rect_handles_all_quadrants() {
        assert_eq!(
            normalize_rect(point(10.0, 20.0), 30.0, 40.0),
            (point(10.0, 20.0), 30.0, 40.0)
        );
        assert_eq!(
            normalize_rect(point(40.0, 60.0), -30.0, -40.0),
            (point(10.0, 20.0), 30.0, 40.0)
        );
        assert_eq!(
            normalize_rect(point(40.0, 20.0), -30.0, 40.0),
            (point(10.0, 20.0), 30.0, 40.0)
        );
        assert_eq!(
            normalize_rect(point(10.0, 60.0), 30.0, -40.0),
            (point(10.0, 20.0), 30.0, 40.0)
        );
    }

    #[test]
    fn hit_test_circle_inside_outside_and_corners() {
        // Perfect circle centered at (50, 50) with radius 50.
        let circle = Shape::Circle {
            origin: point(0.0, 0.0),
            width: 100.0,
            height: 100.0,
        };
        assert!(circle.hit_test(point(50.0, 50.0), 0.0));
        assert!(circle.hit_test(point(50.0, 0.0), 0.0));
        // Corner of bounding box is outside the circular radius.
        assert!(!circle.hit_test(point(5.0, 5.0), 0.0));
        assert!(!circle.hit_test(point(101.0, 50.0), 0.0));

        // Negative width/height is normalized properly.
        let flipped = Shape::Circle {
            origin: point(100.0, 100.0),
            width: -100.0,
            height: -100.0,
        };
        assert!(flipped.hit_test(point(50.0, 50.0), 0.0));
        assert!(!flipped.hit_test(point(5.0, 5.0), 0.0));

        // Non-square true ellipse: 200x60 (rx = 100, ry = 30, center = (100, 30)).
        let ellipse = Shape::Circle {
            origin: point(0.0, 0.0),
            width: 200.0,
            height: 60.0,
        };
        assert!(ellipse.hit_test(point(100.0, 5.0), 0.0));
        assert!(ellipse.hit_test(point(2.0, 30.0), 0.0));
        // Point (10, 10) is inside a pill/stadium of the same bounds, but outside the true ellipse.
        assert!(!ellipse.hit_test(point(10.0, 10.0), 0.0));
        assert!(!ellipse.hit_test(point(2.0, 2.0), 0.0));
    }

    #[test]
    fn hit_test_line_within_and_outside_tolerance() {
        let line = Shape::Line {
            start: point(0.0, 0.0),
            end: point(100.0, 0.0),
        };
        assert!(line.hit_test(point(50.0, 4.0), 6.0));
        assert!(line.hit_test(point(-3.0, 0.0), 6.0));
        assert!(!line.hit_test(point(50.0, 7.0), 6.0));
        assert!(!line.hit_test(point(108.0, 0.0), 6.0));
    }

    #[test]
    fn hit_test_freehand_segment() {
        let freehand = Shape::Freehand {
            points: vec![point(0.0, 0.0), point(50.0, 0.0), point(50.0, 50.0)],
        };
        assert!(freehand.hit_test(point(25.0, 3.0), 6.0));
        assert!(freehand.hit_test(point(53.0, 25.0), 6.0));
        assert!(!freehand.hit_test(point(25.0, 25.0), 6.0));
    }

    #[test]
    fn hit_test_returns_topmost_overlapping_shape() {
        let data = CanvasData {
            zoom: 1.0,
            offset: point(0.0, 0.0),
            shapes: vec![
                Shape::Rect {
                    origin: point(0.0, 0.0),
                    width: 100.0,
                    height: 100.0,
                },
                Shape::Line {
                    start: point(0.0, 50.0),
                    end: point(100.0, 50.0),
                },
            ],
        };
        assert_eq!(data.hit_test_shape(point(50.0, 50.0), 6.0), Some(1));
        assert_eq!(data.hit_test_shape(point(50.0, 10.0), 6.0), Some(0));
        assert_eq!(data.hit_test_shape(point(200.0, 200.0), 6.0), None);
    }

    #[test]
    fn hit_test_tolerance_scales_with_zoom() {
        let mut data = CanvasData {
            zoom: 2.0,
            offset: point(0.0, 0.0),
            shapes: vec![Shape::Line {
                start: point(0.0, 0.0),
                end: point(100.0, 0.0),
            }],
        };
        // At zoom 2.0, 6px screen tolerance is 3.0 world units.
        assert_eq!(data.hit_test_shape(point(50.0, 2.5), 6.0), Some(0));
        assert_eq!(data.hit_test_shape(point(50.0, 4.0), 6.0), None);

        // At zoom 0.5, 6px screen tolerance is 12.0 world units.
        data.zoom = 0.5;
        assert_eq!(data.hit_test_shape(point(50.0, 10.0), 6.0), Some(0));
        assert_eq!(data.hit_test_shape(point(50.0, 13.0), 6.0), None);
    }

    #[test]
    fn translate_shifts_rect_line_and_freehand() {
        let mut rect = Shape::Rect {
            origin: point(10.0, 20.0),
            width: 100.0,
            height: 50.0,
        };
        rect.translate(point(5.0, -3.0));
        match rect {
            Shape::Rect {
                origin,
                width,
                height,
            } => {
                assert_eq!(origin, point(15.0, 17.0));
                assert_eq!(width, 100.0);
                assert_eq!(height, 50.0);
            }
            _ => unreachable!(),
        }

        let mut line = Shape::Line {
            start: point(0.0, 0.0),
            end: point(40.0, 30.0),
        };
        line.translate(point(-10.0, 20.0));
        match line {
            Shape::Line { start, end } => {
                assert_eq!(start, point(-10.0, 20.0));
                assert_eq!(end, point(30.0, 50.0));
            }
            _ => unreachable!(),
        }

        let mut freehand = Shape::Freehand {
            points: vec![point(1.0, 2.0), point(3.0, 4.0)],
        };
        freehand.translate(point(10.0, -5.0));
        match freehand {
            Shape::Freehand { points } => {
                assert_eq!(points, vec![point(11.0, -3.0), point(13.0, -1.0)]);
            }
            _ => unreachable!(),
        }

        let mut circle = Shape::Circle {
            origin: point(10.0, 20.0),
            width: 80.0,
            height: 40.0,
        };
        circle.translate(point(-4.0, 6.0));
        match circle {
            Shape::Circle {
                origin,
                width,
                height,
            } => {
                assert_eq!(origin, point(6.0, 26.0));
                assert_eq!(width, 80.0);
                assert_eq!(height, 40.0);
            }
            _ => unreachable!(),
        }
    }
}
