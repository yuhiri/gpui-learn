use gpui::prelude::*;
use gpui::{
    App, Application, Bounds, Context, Entity, FontWeight, IntoElement, ParentElement, Render,
    RenderOnce, Styled, Window, WindowBounds, WindowOptions, div, px, rgb, size,
};

struct Counter {
    count: i32,
    buttons: Entity<ButtonGrid>,
}

impl Counter {
    fn new(cx: &mut Context<Self>) -> Self {
        let counter = cx.entity();
        let buttons = cx.new(|cx| ButtonGrid::new(counter, cx));
        Self { count: 0, buttons }
    }
}

impl Render for Counter {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        // 外层：铺满窗口，居中放卡片
        div()
            .flex()
            .size_full()
            .justify_center()
            .items_center()
            .bg(rgb(0x0f172a))
            // 卡片：固定宽度、内边距、圆角、阴影、边框
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_6()
                    .w(px(360.0))
                    .p_8()
                    .bg(rgb(0x1e293b))
                    .rounded_lg()
                    .shadow_lg()
                    .border_1()
                    .border_color(rgb(0x334155))
                    // 标题
                    .child(div().text_sm().text_color(rgb(0x94a3b8)).child("COUNTER"))
                    // 计数：大号、加粗、居中
                    .child(
                        div()
                            .text_3xl()
                            .font_weight(FontWeight::BOLD)
                            .text_color(rgb(0xf8fafc))
                            .text_center()
                            .child(format!("{}", self.count)),
                    )
                    // 按钮网格
                    .child(self.buttons.clone()),
            )
    }
}

struct ButtonGrid {
    counter: Entity<Counter>,
}

impl ButtonGrid {
    fn new(counter: Entity<Counter>, _cx: &mut Context<Self>) -> Self {
        Self { counter }
    }
}

#[derive(IntoElement)]
struct ButtonAdd {
    increase: i32,
    counter: Entity<Counter>,
}

impl RenderOnce for ButtonAdd {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let increase = self.increase;
        let counter = self.counter;
        div()
            .id(("increment", increase as usize))
            .flex()
            .justify_center()
            .items_center()
            .py_3()
            .bg(rgb(0x3b82f6))
            .rounded_md()
            .cursor_pointer()
            .text_color(rgb(0xffffff))
            .font_weight(FontWeight::MEDIUM)
            .hover(|s| s.bg(rgb(0x2563eb)))
            .child(format!("+{increase}"))
            .on_click(move |_event, _window, cx| {
                counter.update(cx, |counter, cx| {
                    counter.count += increase;
                    cx.notify();
                });
            })
    }
}

impl Render for ButtonGrid {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        let mut grid = div().grid().grid_cols(3).gap_2();

        for i in 1..10 {
            grid = grid.child(ButtonAdd {
                increase: i,
                counter: self.counter.clone(),
            });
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
