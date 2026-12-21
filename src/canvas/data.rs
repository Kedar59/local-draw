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
	Select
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
    Line {
        start: Point<f32>,
        end: Point<f32>,
    },
    Freehand {
        points: Vec<Point<f32>>,
    },
}

impl CanvasData {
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
}
