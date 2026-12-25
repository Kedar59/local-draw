use super::data::{normalize_rect, CanvasData, PointerEvent, Shape, Tool};
use gpui::{
    actions, canvas, div, outline, point, prelude::*, px, rgb, size, BorderStyle, Bounds, Context,
    CursorStyle, FocusHandle, Focusable, MouseButton, MouseDownEvent, MouseMoveEvent,
    MouseUpEvent, PathBuilder, Pixels, Point, ScrollEvent, Window,
};

const HIT_TEST_TOLERANCE_PX: f32 = 6.0;

actions!(
    canvas,
    [
        TogglePan,
        ToggleDrawLine,
        ToggleSelect,
        ToggleDrawRect,
        ToggleDrawCircle
    ]
);

pub struct CanvasView {
    data: CanvasData,
    is_panning: bool,
    last_mouse_pos: Point<Pixels>,
    tool: Tool,
    draft_shape: Option<Shape>,
    hovered_shape: Option<usize>,
    selected_shape: Option<usize>,
    is_dragging: bool,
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
            hovered_shape: None,
            selected_shape: None,
            is_dragging: false,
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
            Tool::Select => self.handle_select(event, cx),
            Tool::DrawRect => self.handle_draw_box(event, false, cx),
            Tool::DrawCircle => self.handle_draw_box(event, true, cx),
        }
    }
    
    fn current_cursor(&self) -> CursorStyle {
        match self.tool {
            Tool::Pan => {
                if self.is_panning {
                    CursorStyle::ClosedHand
                } else {
                    CursorStyle::OpenHand
                }
            }
            Tool::DrawLine | Tool::DrawRect | Tool::DrawCircle => CursorStyle::Crosshair,
            Tool::Select => {
                if self.is_dragging {
                    CursorStyle::ClosedHand
                } else if self.hovered_shape.is_some() {
                    CursorStyle::PointingHand
                } else {
                    CursorStyle::Arrow
                }
            }
        }
    }
    
    fn handle_panning(&mut self, event: PointerEvent<'_>, cx: &mut Context<Self>) {
        match event {
            PointerEvent::Down(e) => {
                self.is_panning = true;
                self.last_mouse_pos = e.position;
                cx.notify();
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
                cx.notify();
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

    fn handle_draw_box(
        &mut self,
        event: PointerEvent<'_>,
        is_circle: bool,
        cx: &mut Context<Self>,
    ) {
        match event {
            PointerEvent::Down(e) => {
                let origin = self.screen_to_world_px(e.position);
                let shape = if is_circle {
                    Shape::Circle {
                        origin,
                        width: 0.0,
                        height: 0.0,
                    }
                } else {
                    Shape::Rect {
                        origin,
                        width: 0.0,
                        height: 0.0,
                    }
                };
                self.draft_shape = Some(shape);
                cx.notify();
            }
            PointerEvent::Move(e) => {
                let current = self.screen_to_world_px(e.position);
                if let Some(
                    Shape::Rect {
                        origin,
                        width,
                        height,
                    }
                    | Shape::Circle {
                        origin,
                        width,
                        height,
                    },
                ) = &mut self.draft_shape
                {
                    *width = current.x - origin.x;
                    *height = current.y - origin.y;
                    cx.notify();
                }
            }
            PointerEvent::Up(e) => {
                let final_pt = self.screen_to_world_px(e.position);
                if let Some(
                    Shape::Rect { origin, .. } | Shape::Circle { origin, .. },
                ) = self.draft_shape.take()
                {
                    let (norm_origin, norm_w, norm_h) =
                        normalize_rect(origin, final_pt.x - origin.x, final_pt.y - origin.y);
                    if norm_w > 0.0 && norm_h > 0.0 {
                        let shape = if is_circle {
                            Shape::Circle {
                                origin: norm_origin,
                                width: norm_w,
                                height: norm_h,
                            }
                        } else {
                            Shape::Rect {
                                origin: norm_origin,
                                width: norm_w,
                                height: norm_h,
                            }
                        };
                        self.data.shapes.push(shape);
                    }
                    cx.notify();
                }
            }
        }
    }

    fn handle_select(&mut self, event: PointerEvent<'_>, cx: &mut Context<Self>) {
        match event {
            PointerEvent::Down(e) => {
                let world = self.screen_to_world_px(e.position);
                let hit = self.data.hit_test_shape(world, HIT_TEST_TOLERANCE_PX);
                self.hovered_shape = hit;
                self.selected_shape = hit;
                self.is_dragging = hit.is_some();
                self.last_mouse_pos = e.position;
                cx.notify();
            }
            PointerEvent::Move(e) => {
                if self.is_dragging {
                    if let Some(idx) = self.selected_shape {
                        if let Some(shape) = self.data.shapes.get_mut(idx) {
                            let delta_px = e.position - self.last_mouse_pos;
                            let delta = point(
                                f32::from(delta_px.x) / self.data.zoom,
                                f32::from(delta_px.y) / self.data.zoom,
                            );
                            shape.translate(delta);
                            self.last_mouse_pos = e.position;
                            cx.notify();
                        }
                    }
                    return;
                }
                let world = self.screen_to_world_px(e.position);
                let next = self.data.hit_test_shape(world, HIT_TEST_TOLERANCE_PX);
                if next != self.hovered_shape {
                    self.hovered_shape = next;
                    cx.notify();
                }
            }
            PointerEvent::Up(e) => {
                if !self.is_dragging {
                    return;
                }
                if let Some(idx) = self.selected_shape {
                    if let Some(shape) = self.data.shapes.get_mut(idx) {
                        let delta_px = e.position - self.last_mouse_pos;
                        let delta = point(
                            f32::from(delta_px.x) / self.data.zoom,
                            f32::from(delta_px.y) / self.data.zoom,
                        );
                        if delta.x != 0.0 || delta.y != 0.0 {
                            shape.translate(delta);
                        }
                    }
                }
                self.is_dragging = false;
                self.last_mouse_pos = e.position;
                let world = self.screen_to_world_px(e.position);
                self.hovered_shape = self.data.hit_test_shape(world, HIT_TEST_TOLERANCE_PX);
                cx.notify();
            }
        }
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
     	self.hovered_shape = None;
     	self.selected_shape = None;
     	self.is_dragging = false;
     	cx.notify();
    }
    fn toggle_draw_line(&mut self, _:&ToggleDrawLine,_window: &mut Window,cx: &mut Context<Self>){
    	self.tool = Tool::DrawLine;
     	self.is_panning = false;
     	self.draft_shape = None;
     	self.hovered_shape = None;
     	self.selected_shape = None;
     	self.is_dragging = false;
     	cx.notify();
    }
    fn toggle_select(&mut self, _: &ToggleSelect, _window: &mut Window, cx: &mut Context<Self>) {
        self.tool = Tool::Select;
        self.is_panning = false;
        self.draft_shape = None;
        self.hovered_shape = None;
        self.selected_shape = None;
        self.is_dragging = false;
        cx.notify();
    }
    fn toggle_draw_rect(
        &mut self,
        _: &ToggleDrawRect,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.tool = Tool::DrawRect;
        self.is_panning = false;
        self.draft_shape = None;
        self.hovered_shape = None;
        self.selected_shape = None;
        self.is_dragging = false;
        cx.notify();
    }
    fn toggle_draw_circle(
        &mut self,
        _: &ToggleDrawCircle,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.tool = Tool::DrawCircle;
        self.is_panning = false;
        self.draft_shape = None;
        self.hovered_shape = None;
        self.selected_shape = None;
        self.is_dragging = false;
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
                let (top_left, w, h) = normalize_rect(*origin, *width, *height);
                let rect = Bounds::new(to_screen(top_left), size(px(w * zoom), px(h * zoom)));
                window.paint_quad(
                    outline(rect, rgb(0x3b82f6), BorderStyle::Solid).border_widths(px(2.0 * zoom)),
                );
            }
            Shape::Circle {
                origin,
                width,
                height,
            } => {
                let (top_left, w, h) = normalize_rect(*origin, *width, *height);
                if w <= 0.0 || h <= 0.0 {
                    return;
                }
                // 4-segment cubic Bézier approximation of a true ellipse.
                const KAPPA: f32 = 0.55228475;
                let rx = w * 0.5;
                let ry = h * 0.5;
                let cx = top_left.x + rx;
                let cy = top_left.y + ry;
                let ox = rx * KAPPA;
                let oy = ry * KAPPA;

                let mut path_builder = PathBuilder::stroke(px(2.0 * zoom));
                path_builder.move_to(to_screen(point(cx, cy - ry)));
                path_builder.cubic_bezier_to(
                    to_screen(point(cx + rx, cy)),
                    to_screen(point(cx + ox, cy - ry)),
                    to_screen(point(cx + rx, cy - oy)),
                );
                path_builder.cubic_bezier_to(
                    to_screen(point(cx, cy + ry)),
                    to_screen(point(cx + rx, cy + oy)),
                    to_screen(point(cx + ox, cy + ry)),
                );
                path_builder.cubic_bezier_to(
                    to_screen(point(cx - rx, cy)),
                    to_screen(point(cx - ox, cy + ry)),
                    to_screen(point(cx - rx, cy + oy)),
                );
                path_builder.cubic_bezier_to(
                    to_screen(point(cx, cy - ry)),
                    to_screen(point(cx - rx, cy - oy)),
                    to_screen(point(cx - ox, cy - ry)),
                );
                path_builder.close();
                if let Ok(path) = path_builder.build() {
                    window.paint_path(path, rgb(0xa855f7));
                }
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
            .cursor(self.current_cursor())
            .on_action(cx.listener(Self::toggle_draw_line))
            .on_action(cx.listener(Self::toggle_pan))
            .on_action(cx.listener(Self::toggle_select))
            .on_action(cx.listener(Self::toggle_draw_rect))
            .on_action(cx.listener(Self::toggle_draw_circle))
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

    #[test]
    fn cursor_reflects_active_tool_and_pan_state() {
        let (_app, mut window) = open_canvas();

        window.read(|view, _| {
            assert_eq!(view.current_cursor(), CursorStyle::OpenHand);
        });

        window.simulate_mouse_down(point(px(100.0), px(100.0)), MouseButton::Left);
        window.read(|view, _| {
            assert_eq!(view.current_cursor(), CursorStyle::ClosedHand);
        });

        window.simulate_mouse_up(point(px(100.0), px(100.0)), MouseButton::Left);
        window.read(|view, _| {
            assert_eq!(view.current_cursor(), CursorStyle::OpenHand);
        });

        window.update(|view, _window, cx| {
            view.tool = Tool::DrawLine;
            cx.notify();
        });
        window.draw();
        window.read(|view, _| {
            assert_eq!(view.current_cursor(), CursorStyle::Crosshair);
        });

        window.update(|view, _window, cx| {
            view.tool = Tool::Select;
            cx.notify();
        });
        window.draw();
        window.read(|view, _| {
            assert_eq!(view.current_cursor(), CursorStyle::Arrow);
        });

        window.update(|view, _window, cx| {
            view.tool = Tool::DrawRect;
            cx.notify();
        });
        window.draw();
        window.read(|view, _| {
            assert_eq!(view.current_cursor(), CursorStyle::Crosshair);
        });

        window.update(|view, _window, cx| {
            view.tool = Tool::DrawCircle;
            cx.notify();
        });
        window.draw();
        window.read(|view, _| {
            assert_eq!(view.current_cursor(), CursorStyle::Crosshair);
        });
    }

    #[test]
    fn select_tool_hover_changes_cursor_only_over_shapes() {
        let (_app, mut window) = open_canvas();

        window.update(|view, _window, cx| {
            view.tool = Tool::Select;
            cx.notify();
        });
        window.draw();

        // Empty canvas space -> Arrow.
        window.simulate_mouse_move(point(px(10.0), px(10.0)));
        window.read(|view, _| {
            assert_eq!(view.hovered_shape, None);
            assert_eq!(view.current_cursor(), CursorStyle::Arrow);
        });

        // Default rect spans (50, 50) to (190, 140) -> PointingHand.
        window.simulate_mouse_move(point(px(100.0), px(90.0)));
        window.read(|view, _| {
            assert_eq!(view.hovered_shape, Some(0));
            assert_eq!(view.current_cursor(), CursorStyle::PointingHand);
        });

        // Default line spans (50, 180) to (260, 240) -> midpoint (155, 210).
        window.simulate_mouse_move(point(px(155.0), px(210.0)));
        window.read(|view, _| {
            assert_eq!(view.hovered_shape, Some(1));
            assert_eq!(view.current_cursor(), CursorStyle::PointingHand);
        });

        // Back to empty space -> Arrow.
        window.simulate_mouse_move(point(px(400.0), px(400.0)));
        window.read(|view, _| {
            assert_eq!(view.hovered_shape, None);
            assert_eq!(view.current_cursor(), CursorStyle::Arrow);
        });
    }

    #[test]
    fn select_tool_drags_rect_line_and_freehand_and_stops_on_mouse_up() {
        let (_app, mut window) = open_canvas();

        window.update(|view, _window, cx| {
            view.tool = Tool::Select;
            cx.notify();
        });
        window.draw();

        // Drag default rect (origin 50, 50) by (+20, +15), then +10, +5 on mouse up.
        window.simulate_mouse_down(point(px(100.0), px(90.0)), MouseButton::Left);
        window.read(|view, _| {
            assert!(view.is_dragging);
            assert_eq!(view.selected_shape, Some(0));
            assert_eq!(view.current_cursor(), CursorStyle::ClosedHand);
        });
        window.simulate_mouse_move(point(px(120.0), px(105.0)));
        window.simulate_mouse_up(point(px(130.0), px(110.0)), MouseButton::Left);
        // Moving after mouse up must not keep dragging.
        window.simulate_mouse_move(point(px(200.0), px(200.0)));

        window.read(|view, _| {
            assert!(!view.is_dragging);
            match &view.data.shapes[0] {
                Shape::Rect { origin, .. } => assert_eq!(*origin, point(80.0, 70.0)),
                _ => unreachable!(),
            }
        });

        // Drag default line ((50, 180) -> (260, 240)) from midpoint (155, 210) by (+10, -20).
        window.simulate_mouse_down(point(px(155.0), px(210.0)), MouseButton::Left);
        window.simulate_mouse_move(point(px(165.0), px(190.0)));
        window.simulate_mouse_up(point(px(165.0), px(190.0)), MouseButton::Left);
        window.read(|view, _| match &view.data.shapes[1] {
            Shape::Line { start, end } => {
                assert_eq!(*start, point(60.0, 160.0));
                assert_eq!(*end, point(270.0, 220.0));
            }
            _ => unreachable!(),
        });

        // Drag default freehand (starts at (60, 280)) by (+15, +25).
        window.simulate_mouse_down(point(px(60.0), px(280.0)), MouseButton::Left);
        window.simulate_mouse_move(point(px(75.0), px(305.0)));
        window.simulate_mouse_up(point(px(75.0), px(305.0)), MouseButton::Left);
        window.read(|view, _| match &view.data.shapes[2] {
            Shape::Freehand { points } => {
                assert_eq!(points[0], point(75.0, 305.0));
                assert_eq!(points[1], point(125.0, 285.0));
                assert_eq!(points[2], point(175.0, 335.0));
                assert_eq!(points[3], point(235.0, 310.0));
            }
            _ => unreachable!(),
        });
    }

    #[test]
    fn select_tool_drag_respects_zoom_level() {
        let (_app, mut window) = open_canvas();

        window.update(|view, _window, cx| {
            view.tool = Tool::Select;
            view.data.zoom = 2.0;
            cx.notify();
        });
        window.draw();

        // Rect (50, 50)..(190, 140) in world -> (100, 100)..(380, 280) on screen at zoom 2.0.
        window.simulate_mouse_down(point(px(150.0), px(150.0)), MouseButton::Left);
        window.simulate_mouse_move(point(px(190.0), px(170.0)));
        window.simulate_mouse_up(point(px(190.0), px(170.0)), MouseButton::Left);

        window.read(|view, _| match &view.data.shapes[0] {
            Shape::Rect { origin, .. } => assert_eq!(*origin, point(70.0, 60.0)),
            _ => unreachable!(),
        });
    }

    #[test]
    fn draw_rect_creates_normalized_shape_and_ignores_zero_size() {
        let (_app, mut window) = open_canvas();
        let initial_len = window.read(|view, _| view.data.shapes.len());

        window.update(|view, _window, cx| {
            view.tool = Tool::DrawRect;
            cx.notify();
        });
        window.draw();

        // Zero-area click should not commit a shape.
        window.simulate_mouse_down(point(px(300.0), px(300.0)), MouseButton::Left);
        window.simulate_mouse_up(point(px(300.0), px(300.0)), MouseButton::Left);
        window.read(|view, _| {
            assert!(view.draft_shape.is_none());
            assert_eq!(view.data.shapes.len(), initial_len);
        });

        // Dragging up-left should normalize origin and size.
        window.simulate_mouse_down(point(px(400.0), px(350.0)), MouseButton::Left);
        window.simulate_mouse_move(point(px(320.0), px(300.0)));
        window.draw();
        window.simulate_mouse_up(point(px(320.0), px(300.0)), MouseButton::Left);

        window.read(|view, _| {
            assert!(view.draft_shape.is_none());
            assert_eq!(view.data.shapes.len(), initial_len + 1);
            match view.data.shapes.last().unwrap() {
                Shape::Rect {
                    origin,
                    width,
                    height,
                } => {
                    assert_eq!(*origin, point(320.0, 300.0));
                    assert_eq!(*width, 80.0);
                    assert_eq!(*height, 50.0);
                }
                _ => unreachable!(),
            }
        });
    }

    #[test]
    fn draw_circle_creates_normalized_shape_and_is_selectable() {
        let (_app, mut window) = open_canvas();
        let initial_len = window.read(|view, _| view.data.shapes.len());

        window.update(|view, _window, cx| {
            view.tool = Tool::DrawCircle;
            cx.notify();
        });
        window.draw();

        // Draw a 100x60 pill/ellipse shape.
        window.simulate_mouse_down(point(px(300.0), px(300.0)), MouseButton::Left);
        window.simulate_mouse_move(point(px(400.0), px(360.0)));
        window.draw();
        window.simulate_mouse_up(point(px(400.0), px(360.0)), MouseButton::Left);

        window.read(|view, _| {
            assert!(view.draft_shape.is_none());
            assert_eq!(view.data.shapes.len(), initial_len + 1);
            match view.data.shapes.last().unwrap() {
                Shape::Circle {
                    origin,
                    width,
                    height,
                } => {
                    assert_eq!(*origin, point(300.0, 300.0));
                    assert_eq!(*width, 100.0);
                    assert_eq!(*height, 60.0);
                }
                _ => unreachable!(),
            }
        });

        // Switch to Select, verify corner misses and center hits/drags.
        window.update(|view, _window, cx| {
            view.tool = Tool::Select;
            cx.notify();
        });
        window.draw();

        window.simulate_mouse_move(point(px(302.0), px(302.0)));
        window.read(|view, _| {
            assert_eq!(view.hovered_shape, None);
        });

        window.simulate_mouse_down(point(px(350.0), px(330.0)), MouseButton::Left);
        window.simulate_mouse_move(point(px(370.0), px(345.0)));
        window.simulate_mouse_up(point(px(370.0), px(345.0)), MouseButton::Left);
        window.read(|view, _| match view.data.shapes.last().unwrap() {
            Shape::Circle { origin, .. } => assert_eq!(*origin, point(320.0, 315.0)),
            _ => unreachable!(),
        });
    }
}