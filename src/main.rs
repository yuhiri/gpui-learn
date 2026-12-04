use std::time::Duration;

use gpui::{
    App, Application, Bounds, Context, Entity, FocusHandle, Focusable, FontWeight, IntoElement,
    KeyBinding, ParentElement, Render, RenderOnce, Styled, Task, Window, WindowBounds,
    WindowOptions, actions, div, px, rgb, size,
};
use gpui::{prelude::*, rgba};

actions!(counter, [Increment, Decrement]);

struct Counter {
    count: i32,
    loading: bool,
    buttons: Entity<ButtonGrid>,
    focus_handle: FocusHandle,
    // 持有任务句柄，否则任务会被取消
    _load_task: Option<Task<()>>,
}

impl Counter {
    fn new(cx: &mut Context<Self>) -> Self {
        let counter = cx.entity();
        let buttons = cx.new(|cx| ButtonGrid::new(counter, cx));
        Self {
            count: 0,
            loading: false,
            buttons,
            focus_handle: cx.focus_handle(),
            _load_task: None,
        }
    }

    // 模拟一次耗时 2 秒的加载，完成后 count += 10
    fn start_load(&mut self, cx: &mut Context<Self>) {
        if self.loading {
            return;
        }
        self.loading = true;
        cx.notify();

        // cx.spawn 返回 Task，闭包拿到 WeakEntity<Counter> 和 AsyncApp
        self._load_task = Some(cx.spawn(async move |weak_self, cx| {
            // 后台等待 2 秒
            cx.background_executor().timer(Duration::from_secs(2)).await;

            // 回到视图更新状态；视图可能已被释放，所以 update 返回 Result
            let _ = weak_self.update(cx, |this, cx| {
                this.count += 10;
                this.loading = false;
                cx.notify();
            });
        }));
    }
}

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
            .track_focus(&self.focus_handle)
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
                    .child(
                        div()
                            .text_xs()
                            .text_color(rgb(0x64748b))
                            .text_center()
                            .child("⌘= 加一    ⌘- 减一"),
                    )
                    // 异步加载按钮
                    .child(
                        div()
                            .id("load")
                            .flex()
                            .justify_center()
                            .items_center()
                            .py_3()
                            .rounded_md()
                            .cursor_pointer()
                            .text_color(rgb(0xffffff))
                            .font_weight(FontWeight::MEDIUM)
                            // 加载中变灰、不可点
                            .bg(if self.loading {
                                rgba(0x566a86e8)
                            } else {
                                rgb(0x10b981)
                            })
                            .hover(|s| s.bg(rgb(0x059669)))
                            .child(if self.loading {
                                "加载中…".to_string()
                            } else {
                                "加载 +10".to_string()
                            })
                            .on_click(cx.listener(|this, _event, _window, cx| {
                                this.start_load(cx);
                            })),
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
                let handle = counter.read(cx).focus_handle.clone();
                window.focus(&handle);
                counter
            },
        )
        .unwrap();
    });
}
