use gpui::prelude::*;
use gpui::{
    App, Application, Bounds, Context, Entity, IntoElement, ParentElement, Render, Styled, Window,
    WindowBounds, WindowOptions, div, px, rgb, size,
};

// 父视图：保存计数，并持有一个子视图的句柄。
struct Counter {
    count: i32,
    buttons: Entity<ButtonGrid>,
}

impl Counter {
    fn new(cx: &mut Context<Self>) -> Self {
        // cx.entity() 拿到自己的句柄，交给子视图
        let counter = cx.entity();
        // cx.new 创建子视图，返回 Entity<ButtonGrid>
        let buttons = cx.new(|cx| ButtonGrid::new(counter, cx));
        Self { count: 0, buttons }
    }
}

impl Render for Counter {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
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
            // Entity 实现了 IntoElement，可以直接当子元素；clone 只是复制句柄
            .child(self.buttons.clone())
    }
}

// 子视图：只负责画按钮，通过 Entity<Counter> 改父的状态。
struct ButtonGrid {
    counter: Entity<Counter>,
}

impl ButtonGrid {
    fn new(counter: Entity<Counter>, _cx: &mut Context<Self>) -> Self {
        Self { counter }
    }
}

impl Render for ButtonGrid {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let mut grid = div().grid().grid_cols(3).gap_2();

        for i in 1..10 {
            // 每个按钮的闭包都要一份句柄，所以先 clone
            let counter = self.counter.clone();
            grid = grid.child(
                div()
                    .id(("increment", i as usize))
                    .px_4()
                    .py_2()
                    .bg(rgb(0x3b82f6))
                    .rounded_md()
                    .cursor_pointer()
                    .hover(|s| s.bg(rgb(0x2563eb)))
                    .child(format!("+{i}"))
                    .on_click(cx.listener(move |_this, _event, _window, cx| {
                        // 通过句柄修改父视图的状态
                        counter.update(cx, |counter, cx| {
                            counter.count += i;
                            // notify 通知的是 Counter 的观察者，父视图会重画
                            cx.notify();
                        });
                    })),
            );
        }

        grid
    }
}

fn main() {
    Application::new().run(|cx: &mut App| {
        let bounds = Bounds::centered(None, size(px(500.0), px(500.0)), cx);
        cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                ..Default::default()
            },
            |_, cx| cx.new(|cx| Counter::new(cx)),
        )
        .unwrap();
    });
}
