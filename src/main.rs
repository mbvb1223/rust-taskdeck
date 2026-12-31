use gpui::{
    AppContext, Context, IntoElement, ParentElement, QuitMode, Render, Styled, TaskExt, Window,
    div, rgb,
};

struct Greeting;

impl Render for Greeting {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().text_color(rgb(0xffffff)).child("aaaa")
    }
}

fn main() {
    gpui_platform::application()
        .with_quit_mode(QuitMode::LastWindowClosed)
        .run(|cx| {
            cx.open_window(Default::default(), |_, cx| cx.new(|_| Greeting))
                .detach_and_log_err(cx);
            cx.activate(true);
        });
}
