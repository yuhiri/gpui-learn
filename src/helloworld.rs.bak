use gpui::{
    App, AppContext, Application, Bounds, Context, IntoElement, ParentElement, Render,
    SharedString, Styled, Window, WindowBounds, WindowOptions, div, px, rgb, size,
};

// HelloWorld 是视图：它保存状态，并实现 Render 决定每帧画什么
struct HelloWorld {
    text: SharedString,
}

// 视图就是实现了 Render 的 Entity。GPUI 每帧调用 render，render 返回一棵元素树。
impl Render for HelloWorld {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        // div() 用链式方法设置样式，写法类似 Tailwind
        div()
            .flex()
            .flex_col()
            .gap_3()
            .bg(rgb(0x505050))
            .size(px(500.0))
            .justify_center()
            .items_center()
            .shadow_lg()
            .border_1()
            .border_color(rgb(0x0000ff))
            .text_xl()
            .text_color(rgb(0xffffff))
            .child(format!("Hello, {}!", &self.text))
            .child(
                div()
                    .flex()
                    .gap_2()
                    .child(div().size_8().bg(gpui::red()))
                    .child(div().size_8().bg(gpui::green()))
                    .child(div().size_8().bg(gpui::blue()))
                    .child(div().size_8().bg(gpui::yellow()))
                    .child(div().size_8().bg(gpui::black()))
                    .child(div().size_8().bg(gpui::white())),
            )
    }
}

fn main() {
    // app 的入口
    Application::new().run(|cx: &mut App| {
        let bounds = Bounds::centered(None, size(px(500.0), px(500.0)), cx);
        // 开一个窗口，闭包里返回这个窗口的根视图
        cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                ..Default::default()
            },
            |_, cx| {
                // 把 HelloWorld 交给 GPUI 托管，返回 Entity<HelloWorld>
                cx.new(|_| HelloWorld {
                    text: "World! Yuhiri".into(),
                })
            },
        )
        .unwrap();
    });
}
