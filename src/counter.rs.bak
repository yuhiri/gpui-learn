use gpui::prelude::*;
use gpui::{
    App, Application, Bounds, Context, IntoElement, ParentElement, Render, Styled, Window,
    WindowBounds, WindowOptions, div, px, rgb, size,
};

// Counter 是视图：它保存一个计数，并实现 Render 决定每帧画什么。
struct Counter {
    count: i32,
}

impl Render for Counter {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .flex()
            .flex_col()
            .gap_4()
            .bg(rgb(0x1e1e1e))
            .size_full()
            .justify_center()
            .items_center()
            .text_color(rgb(0xffffff))
            // 显示当前计数
            .child(div().text_2xl().child(format!("count = {}", self.count)))
            // 按钮：点击后计数加一
            .child(
                div()
                    .id("increment")
                    .px_4()
                    .py_2()
                    .bg(rgb(0x3b82f6))
                    .rounded_md()
                    .cursor_pointer()
                    .hover(|s| s.bg(rgb(0x2563eb)))
                    .child("+1")
                    // cx.listener 把回调绑定到当前视图，回调第一个参数是 &mut self
                    .on_click(cx.listener(|this, _event, _window, cx| {
                        this.count += 1;
                        // 不调用 notify，改了状态界面也不会刷新
                        cx.notify();
                    })),
            )
    }
}

fn main() {
    // Application 是整个 app 的入口。
    Application::new().run(|cx: &mut App| {
        let bounds = Bounds::centered(None, size(px(500.0), px(500.0)), cx);
        // open_window 开一个窗口，闭包返回这个窗口的根视图。
        cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                ..Default::default()
            },
            |_, cx| {
                // cx.new 把 Counter 交给 GPUI 托管，返回 Entity<Counter>。
                cx.new(|_cx| Counter { count: 0 })
            },
        )
        .unwrap();
    });
}
