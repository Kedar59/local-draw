use super::data::{CanvasData, Shape};
use gpui::{
    canvas, div, fill, point, prelude::*, px, rgb, size, Bounds, Context, MouseButton,
    MouseDownEvent, MouseMoveEvent, MouseUpEvent, Pixels, Point, ScrollEvent, Window,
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
        bounds: gpui::Bounds<Pixels>,
        state: (f32, Point<f32>),
        window: &mut Window,
        _cx: &mut gpui::App,
    ) {
        let (zoom, offset) = state;
        // World coordinates & size of the dot
        let world_pos = point(100.0, 100.0);
        let world_size = 10.0;
        // Apply: screen_point = (world_point * zoom) + offset
        let screen_x = (world_pos.x * zoom) + offset.x;
        let screen_y = (world_pos.y * zoom) + offset.y;
        let scaled_size = world_size * zoom;

        let dot = Bounds::new(
            bounds.origin + point(px(screen_x), px(screen_y)),
            size(px(scaled_size), px(scaled_size)),
        );
        window.paint_quad(fill(dot, rgb(0xffffff)));
    }
}

impl Render for CanvasView {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let zoom = self.data.zoom;
        let offset = self.data.offset;

        div()
            .size_full()
            .on_mouse_down(MouseButton::Left, cx.listener(Self::handle_mouse_down))
            .on_mouse_move(cx.listener(Self::handle_mouse_move))
            .on_mouse_up(MouseButton::Left, cx.listener(Self::handle_mouse_up))
            .on_scroll(cx.listener(Self::handle_scroll_wheel))
            .child(
                canvas(
                    move |_bounds, _window, _cx| (zoom, offset),
                    Self::paint_canvas,
                )
                .size_full(),
            )
    }
}