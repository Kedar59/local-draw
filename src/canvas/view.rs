use super::data::{CanvasData, Shape};
use gpui::{
    canvas, div, fill, point, prelude::*, px, rgb, size, Bounds, Context, MouseButton,
    MouseDownEvent, MouseMoveEvent, MouseUpEvent, PathBuilder, Pixels, Point, ScrollEvent, Window,
};

pub struct CanvasView {
    data: CanvasData,
    is_panning: bool,
    last_mouse_pos: Point<Pixels>,
}

impl CanvasView {
    pub fn new() -> Self {
        Self {
            data: CanvasData::default(),
            is_panning: false,
            last_mouse_pos: Point::new(px(0.0), px(0.0)),
        }
    }

    fn handle_mouse_down(
        &mut self,
        event: &MouseDownEvent,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) {
        self.is_panning = true;
        self.last_mouse_pos = event.position;
    }

    fn handle_mouse_move(
        &mut self,
        event: &MouseMoveEvent,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if !self.is_panning {
            return;
        }

        let delta = event.position - self.last_mouse_pos;
        self.data.offset.x += f32::from(delta.x);
        self.data.offset.y += f32::from(delta.y);
        self.last_mouse_pos = event.position;

        cx.notify();
    }

    fn handle_mouse_up(
        &mut self,
        _event: &MouseUpEvent,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) {
        self.is_panning = false;
    }

    fn handle_scroll_wheel(
        &mut self,
        event: &ScrollEvent,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let scroll_delta = event.delta.pixel_delta(px(16.0));
        let dy = f32::from(scroll_delta.y);
        if dy == 0.0 {
            return;
        }
        let zoom_factor = if dy > 0.0 { 1.1 } else { 0.9 };

        let old_zoom = self.data.zoom;
        let new_zoom = (old_zoom * zoom_factor).clamp(0.1, 10.0);

        let mouse_x = f32::from(event.position.x);
        let mouse_y = f32::from(event.position.y);

        // 1. World position under cursor before zoom
        let world_x = (mouse_x - self.data.offset.x) / old_zoom;
        let world_y = (mouse_y - self.data.offset.y) / old_zoom;

        // 2. New offset to keep that world point pinned under cursor
        self.data.offset.x = mouse_x - (world_x * new_zoom);
        self.data.offset.y = mouse_y - (world_y * new_zoom);
        self.data.zoom = new_zoom;

        cx.notify();
    }

    fn _draw_canvas(&mut self, _bounds: gpui::Bounds<Pixels>, _window: &mut Window) {
        // Apply screen_point = (world_point * self.data.zoom) + self.data.offset when painting here
    }

    fn paint_canvas(
        bounds: Bounds<Pixels>,
        state: (f32, Point<f32>, Vec<Shape>),
        window: &mut Window,
        _cx: &mut gpui::App,
    ) {
        let (zoom, offset, shapes) = state;
    
        let to_screen = |world: Point<f32>| -> Point<Pixels> {
            bounds.origin + point(
            	px((world.x * zoom) + offset.x),
                px((world.y * zoom) + offset.y),
            )
        };
    
        for shape in shapes {
            match shape {
                Shape::Rect {
                    origin,
                    width,
                    height,
                } => {
                    let rect = Bounds::new(
                        to_screen(origin),
                        size(px(width * zoom), px(height * zoom)),
                    );
                    window.paint_quad(fill(rect, rgb(0x3b82f6)));
                }
                Shape::Line { start, end } => {
                    let mut path_builder = PathBuilder::stroke(px(3.0 * zoom));
                    path_builder.move_to(to_screen(start));
                    path_builder.line_to(to_screen(end));
                    if let Ok(path) = path_builder.build() {
                    window.paint_path(path, rgb(0x22c55e));
                    }
                }
                Shape::Freehand { points } => {
                    if let Some((first, rest)) = points.split_first() {
                        let mut path_builder = PathBuilder::stroke(px(2.0 * zoom));
                        path_builder.move_to(to_screen(*first));
                        for p in rest {
                            path_builder.line_to(to_screen(*p));
                        }
                        if let Ok(path) = path_builder.build() {
                            window.paint_path(path, rgb(0xf59e0b));
                        }
                    }
                }
            }
        }
    }
}

impl Render for CanvasView {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let zoom = self.data.zoom;
        let offset = self.data.offset;
        let shapes = self.data.shapes.clone();
        
        // Read-only text box world position & size
        let box_world = point(220.0_f32, 50.0_f32);
        let box_x = px((box_world.x * zoom) + offset.x);
        let box_y = px((box_world.y * zoom) + offset.y);
        let box_w = px(180.0 * zoom);
        let box_h = px(60.0 * zoom);
        div()
            .size_full()
            .on_mouse_down(MouseButton::Left, cx.listener(Self::handle_mouse_down))
            .on_mouse_move(cx.listener(Self::handle_mouse_move))
            .on_mouse_up(MouseButton::Left, cx.listener(Self::handle_mouse_up))
            .on_scroll(cx.listener(Self::handle_scroll_wheel))
            .child(
                canvas(
                    move |_bounds, _window, _cx| (zoom, offset,shapes.clone()),
                    Self::paint_canvas,
                )
                .size_full(),
            ).child(
                div()
                    .absolute()
                    .left(box_x)
                    .top(box_y)
                    .w(box_w)
                    .h(box_h)
                    .p(px(12.0 * zoom))
                    .bg(rgb(0x1f2937))
                    .text_color(rgb(0xffffff))
                    .text_size(px(16.0 * zoom))
                    .child("Hello Canvas!"),
            )
    }
}