mod canvas;
use canvas::DrawingCanvas;
use gpui::{
    App, AppContext, Bounds,Context, QuitMode, TaskExt, Window, WindowBounds, WindowOptions, px, size,
};
use gpui_platform::application;

fn create_canvas(_cx: &mut Context<DrawingCanvas>) -> DrawingCanvas {
    DrawingCanvas::new()
}

fn build_root_view(_window: &mut Window, cx: &mut App) -> gpui::Entity<DrawingCanvas> {
    cx.new(create_canvas)
}

fn on_app_launch(cx: &mut App) {
    let bounds = Bounds::centered(None, size(px(800.0), px(600.0)), cx);
    cx.open_window(
        WindowOptions {
            window_bounds: Some(WindowBounds::Maximized(bounds)),
            ..Default::default()
        },
        build_root_view,
    )
    .detach_and_log_err(cx);
    cx.activate(true);
}
fn main() {
    application()
        .with_quit_mode(QuitMode::LastWindowClosed)
        .run(on_app_launch);
}
