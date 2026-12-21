use super::data::{CanvasData, Shape, Tool, PointerEvent};
use gpui::{
    actions, canvas, div, fill, point, prelude::*, px, rgb, size, Bounds, Context, FocusHandle,
    Focusable, MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent, PathBuilder, Pixels,
    Point, ScrollEvent, Window,
};

actions!(canvas, [TogglePan, ToggleDrawLine, ToggleSelect]);

pub struct CanvasView {
    data: CanvasData,
    is_panning: bool,
    last_mouse_pos: Point<Pixels>,
    tool: Tool,
    draft_shape: Option<Shape>,
    focus_handle: FocusHandle,
}

impl Focusable for CanvasView {
    fn focus_handle(&self, _cx: &gpui::App) -> FocusHandle {
        self.focus_handle.clone()
    }
}

impl CanvasView {
    pub fn new(cx: &mut Context<Self>) -> Self {
        Self {
            data: CanvasData::default(),
            is_panning: false,
            last_mouse_pos: Point::new(px(0.0), px(0.0)),
            tool: Tool::Pan,
            draft_shape: None,
            focus_handle: cx.focus_handle(),
        }
    }
    
    fn screen_to_world_px(&self, pos: Point<Pixels>) -> Point<f32> {
        self.data
            .screen_to_world(point(f32::from(pos.x), f32::from(pos.y)))
    }
    
    fn handle_mouse_down(
        &mut self,
        event: &MouseDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.focus_handle.focus(window, cx);
        self.dispatch_pointer(PointerEvent::Down(event), cx);
    }
    
    fn handle_mouse_move(
        &mut self,
        event: &MouseMoveEvent,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.dispatch_pointer(PointerEvent::Move(event), cx);
    }
    
    fn handle_mouse_up(
        &mut self,
        event: &MouseUpEvent,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.dispatch_pointer(PointerEvent::Up(event), cx);
    }
    
    fn dispatch_pointer(&mut self, event: PointerEvent<'_>, cx: &mut Context<Self>) {
        match self.tool {
            Tool::Pan => self.handle_panning(event, cx),
            Tool::DrawLine => self.handle_draw_line(event, cx),
            Tool::Select => self.handle_select(event,cx)
        }
    }
    
    fn handle_panning(&mut self, event: PointerEvent<'_>, cx: &mut Context<Self>) {
        match event {
            PointerEvent::Down(e) => {
                self.is_panning = true;
                self.last_mouse_pos = e.position;
            }
            PointerEvent::Move(e) => {
                if !self.is_panning {
                    return;
                }
                let delta = e.position - self.last_mouse_pos;
                self.data
                    .pan_by(point(f32::from(delta.x), f32::from(delta.y)));
                self.last_mouse_pos = e.position;
                cx.notify();
            }
            PointerEvent::Up(_) => {
                self.is_panning = false;
            }
        }
    }
    
    fn handle_draw_line(&mut self, event: PointerEvent<'_>, cx: &mut Context<Self>) {
        match event {
            PointerEvent::Down(e) => {
            	let start = self.screen_to_world_px(e.position);
                self.draft_shape = Some(Shape::Line { start, end: start });
                cx.notify();
            }
            PointerEvent::Move(e) => {
                let new_end = self.screen_to_world_px(e.position);
                if let Some(Shape::Line { end, .. }) = &mut self.draft_shape {
                    *end = new_end;
                    cx.notify();
                }
            }
            PointerEvent::Up(e) => {
            	let final_end = self.screen_to_world_px(e.position);
                if let Some(Shape::Line { start, .. }) = self.draft_shape.take() {
                    if start != final_end {
                        self.data.shapes.push(Shape::Line {
                        	start,
                            end: final_end,
                        });
                    }
                    cx.notify();
                }
            }
        }
    }

    fn handle_select(&mut self, event: PointerEvent<'_>, cx: &mut Context<Self>) {
        match event {
            PointerEvent::Down(_e) => {
                // Hit-test element under e.position and begin selection/drag
            }
            PointerEvent::Move(_e) => {
                // If dragging a selected element, update its position
            }
            PointerEvent::Up(_e) => {
                // Finish drag / drop element
            }
        }
        cx.notify();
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
        let cursor = point(f32::from(event.position.x), f32::from(event.position.y));

        if self.data.zoom_at(cursor, zoom_factor) {
            cx.notify();
        }
    }
    fn toggle_pan(&mut self, _:&TogglePan,_window: &mut Window,cx: &mut Context<Self>){
    	self.tool = Tool::Pan;
     	self.draft_shape = None;
     	cx.notify();
    }
    fn toggle_draw_line(&mut self, _:&ToggleDrawLine,_window: &mut Window,cx: &mut Context<Self>){
    	self.tool = Tool::DrawLine;
     	self.draft_shape = None;
     	cx.notify();
    }
    fn toggle_select(&mut self, _: &ToggleSelect, _window: &mut Window, cx: &mut Context<Self>) {
        self.tool = Tool::Select;
        self.draft_shape = None;
        cx.notify();
    }
    fn _draw_canvas(&mut self, _bounds: gpui::Bounds<Pixels>, _window: &mut Window) {
        // Apply screen_point = (world_point * self.data.zoom) + self.data.offset when painting here
    }

    fn paint_shape(
        shape: &Shape,
        to_screen: &impl Fn(Point<f32>) -> Point<Pixels>,
        zoom: f32,
        window: &mut Window,
    ) {
        match shape {
            Shape::Rect {
                origin,
                width,
                height,
            } => {
                let rect = Bounds::new(
                    to_screen(*origin),
                    size(px(width * zoom), px(height * zoom)),
                );
                window.paint_quad(fill(rect, rgb(0x3b82f6)));
            }
            Shape::Line { start, end } => {
                let mut path_builder = PathBuilder::stroke(px(3.0 * zoom));
                path_builder.move_to(to_screen(*start));
                path_builder.line_to(to_screen(*end));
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

    fn paint_canvas(
        bounds: Bounds<Pixels>,
        (data, draft_shape): (CanvasData, Option<Shape>),
        window: &mut Window,
        _cx: &mut gpui::App,
    ) {
        let zoom = data.zoom;

        let to_screen = |world: Point<f32>| -> Point<Pixels> {
            let screen = data.world_to_screen(world);
            bounds.origin + point(px(screen.x), px(screen.y))
        };

        for shape in &data.shapes {
            Self::paint_shape(shape, &to_screen, zoom, window);
        }

        if let Some(draft) = &draft_shape {
            Self::paint_shape(draft, &to_screen, zoom, window);
        }
    }
}

impl Render for CanvasView {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let zoom = self.data.zoom;
        let canvas_data = self.data.clone();
        let draft_shape = self.draft_shape.clone();

        // Read-only text box world position & size
        let box_world = point(220.0_f32, 50.0_f32);
        let box_screen = self.data.world_to_screen(box_world);
        let box_x = px(box_screen.x);
        let box_y = px(box_screen.y);
        let box_w = px(180.0 * zoom);
        let box_h = px(60.0 * zoom);
        div()
            .key_context("Canvas")
            .track_focus(&self.focus_handle)
            .size_full()
            .on_action(cx.listener(Self::toggle_draw_line))
            .on_action(cx.listener(Self::toggle_pan))
            .on_action(cx.listener(Self::toggle_select))
            .on_mouse_down(MouseButton::Left, cx.listener(Self::handle_mouse_down))
            .on_mouse_move(cx.listener(Self::handle_mouse_move))
            .on_mouse_up(MouseButton::Left, cx.listener(Self::handle_mouse_up))
            .on_scroll(cx.listener(Self::handle_scroll_wheel))
            .child(
                canvas(
                    move |_bounds, _window, _cx| (canvas_data.clone(), draft_shape.clone()),
                    Self::paint_canvas,
                )
                .size_full(),
            )
            .child(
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

#[cfg(test)]
mod tests {
    use super::super::data::{MAX_ZOOM, MIN_ZOOM};
    use super::*;
    use gpui::TestApp;

    fn open_canvas() -> (TestApp, gpui::TestAppWindow<CanvasView>) {
        let mut app = TestApp::new();
        let mut window = app.open_window(|_window, cx| CanvasView::new(cx));
        // Initial draw ensures layout bounds & hitboxes exist before simulating events.
        window.draw();
        (app, window)
    }

    #[test]
    fn left_drag_pans_canvas_and_stops_on_mouse_up() {
        let (_app, mut window) = open_canvas();

        window.simulate_mouse_down(point(px(100.0), px(100.0)), MouseButton::Left);
        window.simulate_mouse_move(point(px(140.0), px(125.0)));
        window.simulate_mouse_up(point(px(140.0), px(125.0)), MouseButton::Left);
        // Moving after mouse_up must not pan further.
        window.simulate_mouse_move(point(px(200.0), px(200.0)));

        window.read(|view, _| {
            assert_eq!(view.data.offset, point(40.0, 25.0));
            assert!(!view.is_panning);
        });
    }

    #[test]
    fn mouse_move_without_mouse_down_does_not_pan() {
        let (_app, mut window) = open_canvas();

        window.simulate_mouse_move(point(px(50.0), px(50.0)));
        window.simulate_mouse_move(point(px(180.0), px(240.0)));

        window.read(|view, _| {
            assert_eq!(view.data.offset, point(0.0, 0.0));
            assert!(!view.is_panning);
        });
    }

    #[test]
    fn scroll_zooms_around_cursor_and_keeps_world_point_pinned() {
        let (_app, mut window) = open_canvas();
        let cursor = point(px(250.0), px(180.0));
        let cursor_f = point(250.0, 180.0);

        let before = window.read(|view, _| view.data.screen_to_world(cursor_f));
        window.simulate_scroll(cursor, point(px(0.0), px(16.0)));
        window.draw();
        let after = window.read(|view, _| view.data.screen_to_world(cursor_f));

        window.read(|view, _| {
            assert!((view.data.zoom - 1.1).abs() < 1e-4);
        });
        assert!((before.x - after.x).abs() < 1e-3);
        assert!((before.y - after.y).abs() < 1e-3);
    }

    #[test]
    fn zero_vertical_scroll_is_noop() {
        let (_app, mut window) = open_canvas();

        window.simulate_scroll(point(px(100.0), px(100.0)), point(px(12.0), px(0.0)));

        window.read(|view, _| {
            assert_eq!(view.data.zoom, 1.0);
            assert_eq!(view.data.offset, point(0.0, 0.0));
        });
    }

    #[test]
    fn scroll_respects_zoom_limits_and_renders() {
        let (_app, mut window) = open_canvas();
        let cursor = point(px(200.0), px(200.0));

        for _ in 0..50 {
            window.simulate_scroll(cursor, point(px(0.0), px(16.0)));
        }
        window.read(|view, _| assert_eq!(view.data.zoom, MAX_ZOOM));

        for _ in 0..100 {
            window.simulate_scroll(cursor, point(px(0.0), px(-16.0)));
        }
        window.read(|view, _| assert_eq!(view.data.zoom, MIN_ZOOM));

        // Verify paint_canvas & render succeed at extreme zoom.
        window.draw();
    }
}