use gpui::{
    canvas, fill, point, px, rgb, size,App , Bounds, Context, IntoElement, Pixels, Render, Styled, Window,
};

// `pub` makes this struct visible to main.rs
pub struct DrawingCanvas {
    // fields like offset_x, offset_y, shapes, etc.
}

impl DrawingCanvas {
    // `pub` constructor so main.rs can create it cleanly
    pub fn new() -> Self {
        Self {}
    }
}

fn prepaint(_bounds: Bounds<Pixels>, _window: &mut Window, _cx: &mut App) {}


fn paint(bounds: Bounds<Pixels>, _prepaint_data: (), window: &mut Window, _cx: &mut App) {
    let dot = Bounds::new(
        bounds.origin + point(px(100.0), px(100.0)),
        size(px(10.0), px(10.0)),
    );
    window.paint_quad(fill(dot, rgb(0xffffff)));
}
// Trait implementations (like `Render`) are automatically usable once the struct is `pub`
impl Render for DrawingCanvas {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        canvas(prepaint,paint)
        .size_full()
        .bg(rgb(0x1e1e1e))
    }
}