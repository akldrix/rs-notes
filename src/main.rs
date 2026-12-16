use gpui::{
    App, AppContext, Bounds, Context, IntoElement, KeyBinding, ParentElement, QuitMode, Render,
    Styled, TaskExt, Window, WindowBounds, WindowOptions, actions, div, px, rgb, size,
};
mod app;
mod models;
mod ui;
use gpui_platform::application;

actions!(app, [Quit, ToggleFullscreen]);

fn main() {
    application()
        .with_quit_mode(QuitMode::Default)
        .run(|cx: &mut App| {
            cx.bind_keys([
                KeyBinding::new("cmd-q", Quit, None),
                KeyBinding::new("cmd-ctrl-f", ToggleFullscreen, None),
            ]);
            cx.on_action(|_: &Quit, cx| {
                cx.quit();
            });

            let bounds = Bounds::centered(None, size(px(900.0), px(600.0)), cx);

            cx.open_window(
                WindowOptions {
                    window_bounds: Some(WindowBounds::Windowed(bounds)),
                    ..Default::default()
                },
                |_, cx| cx.new(|cx| app::RsNotes::new(cx)),
            )
            .detach_and_log_err(cx);

            cx.activate(true);
        });
}
