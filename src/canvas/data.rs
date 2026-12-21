use gpui::{point, Point};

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
