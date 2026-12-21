use gpui::Point;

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
            shapes: Vec::new(),
        }
    }
}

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
        points: Vec<Point<f32>>, // <-- THIS is a list of points!
    },
}
