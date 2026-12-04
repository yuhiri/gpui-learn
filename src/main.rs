use gpui::prelude::*;
use gpui::{
    App, Application, Bounds, Context, Entity, FocusHandle, Focusable, FontWeight, IntoElement,
    KeyBinding, ParentElement, Render, RenderOnce, Styled, Window, WindowBounds, WindowOptions,
    actions, div, px, rgb, size,
};

// 定义两个 Action：加一、减一
actions!(counter, [Increment, Decrement]);

struct Counter {
    count: i32,
    buttons: Entity<ButtonGrid>,
    focus_handle: FocusHandle,
}

impl Counter {
    fn new(cx: &mut Context<Self>) -> Self {
        let counter = cx.entity();
        let buttons = cx.new(|cx| ButtonGrid::new(counter, cx));
        Self {
            count: 0,
            buttons,
            // 创建一个焦点句柄，键盘事件靠它路由
            focus_handle: cx.focus_handle(),
        }
    }
}

// 实现 Focusable，让 GPUI 知道这个视图的焦点句柄
impl Focusable for Counter {
    fn focus_handle(&self, _cx: &App) -> FocusHandle {
        self.focus_handle.clone()
    }
}

impl Render for Counter {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .flex()
            .size_full()
            .justify_center()
            .items_center()
            .bg(rgb(0x0f172a))
            // track_focus 让这个元素参与焦点系统
            .track_focus(&self.focus_handle)
            // on_action 监听 Increment，被触发时执行回调
            .on_action(cx.listener(|this, _: &Increment, _window, cx| {
                this.count += 1;
                cx.notify();
            }))
            .on_action(cx.listener(|this, _: &Decrement, _window, cx| {
                this.count -= 1;
                cx.notify();
            }))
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
                    .child(div().text_sm().text_color(rgb(0x94a3b8)).child("COUNTER"))
                    .child(
                        div()
                            .text_3xl()
                            .font_weight(FontWeight::BOLD)
                            .text_color(rgb(0xf8fafc))
                            .text_center()
                            .child(format!("{}", self.count)),
                    )
                    // 提示快捷键
                    .child(
                        div()
                            .text_xs()
                            .text_color(rgb(0x64748b))
                            .text_center()
                            .child("⌘= 加一    ⌘- 减一"),
                    )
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
        // 注册快捷键：cmd-= 触发 Increment，cmd-- 触发 Decrement
        cx.bind_keys([
            KeyBinding::new("cmd-=", Increment, None),
            KeyBinding::new("cmd--", Decrement, None),
        ]);

        let bounds = Bounds::centered(None, size(px(500.0), px(500.0)), cx);
        cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                ..Default::default()
            },
            |window, cx| {
                let counter = cx.new(|cx| Counter::new(cx));
                // 打开窗口后把焦点给 Counter，否则键盘事件收不到
                let handle = counter.read(cx).focus_handle.clone();
                window.focus(&handle);
                counter
            },
        )
        .unwrap();
    });
}
