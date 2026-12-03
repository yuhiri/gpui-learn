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
        // 外层：纵向排列「计数」和「按钮网格」
        let mut buttons = div().grid().grid_cols(3).gap_2();

        for i in 1..10 {
            let a = i;
            buttons = buttons.child(
                div()
                    .id(("increment", i as usize))
                    .px_4()
                    .py_2()
                    .bg(rgb(0x3b82f6))
                    .rounded_md()
                    .cursor_pointer()
                    .hover(|s| s.bg(rgb(0x2563eb)))
                    .child(format!("+{i}"))
                    .on_click(cx.listener(move |this, _event, _window, cx| {
                        this.count += a;
                        cx.notify();
                    })),
            );
        }

        div()
            .flex()
            .flex_col()
            .gap_4()
            .bg(rgb(0x1e1e1e))
            .size_full()
            .justify_center()
            .items_center()
            .text_color(rgb(0xffffff))
            .child(div().text_2xl().child(format!("count = {}", self.count)))
            .child(buttons)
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
