mod canvas;
use canvas::view::{
    CanvasView, ToggleDrawCircle, ToggleDrawLine, ToggleDrawRect, TogglePan, ToggleSelect,
};
use gpui::{
	App, AppContext, Bounds, Context, CursorHideMode, Focusable, KeyBinding, QuitMode, TaskExt, Window, WindowBounds, WindowOptions, px, size,
};
use gpui_platform::application;

fn create_canvas(cx: &mut Context<CanvasView>) -> CanvasView {
    CanvasView::new(cx)
}

fn build_root_view(window: &mut Window, cx: &mut App) -> gpui::Entity<CanvasView> {
    let view = cx.new(create_canvas);
    let focus_handle = view.read(cx).focus_handle(cx);
    window.focus(&focus_handle, cx);
    view
}

fn on_app_launch(cx: &mut App) {
    cx.set_cursor_hide_mode(CursorHideMode::Never);
    let bounds = Bounds::centered(None, size(px(800.0), px(600.0)), cx);
    cx.bind_keys([
        KeyBinding::new("space", TogglePan, Some("Canvas")),
        KeyBinding::new("1", ToggleDrawLine, Some("Canvas")),
        KeyBinding::new("2", ToggleSelect, Some("Canvas")),
        KeyBinding::new("3", ToggleDrawRect, Some("Canvas")),
        KeyBinding::new("4", ToggleDrawCircle, Some("Canvas")),
    ]);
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
