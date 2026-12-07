use std::time::Duration;

use gpui::prelude::*;
use gpui::{
    App, Application, Bounds, Context, DispatchPhase, Element, ElementId, Entity, FocusHandle,
    Focusable, FontWeight, GlobalElementId, Hitbox, HitboxBehavior, InspectorElementId,
    IntoElement, KeyBinding, LayoutId, MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent,
    ParentElement, Pixels, Render, RenderOnce, Style, Styled, Task, WeakEntity, Window,
    WindowBounds, WindowOptions, actions, div, fill, px, relative, rgb, size, solid_background,
};

actions!(counter, [Increment, Decrement]);

const COUNT_BAR_MAX: i32 = 20;

struct CountBar {
    count: i32,
    counter: WeakEntity<Counter>,
}

struct CountBarPrepaintState {
    filled_width: Pixels,
    hitbox: Hitbox,
}

impl IntoElement for CountBar {
    type Element = Self;

    fn into_element(self) -> Self::Element {
        self
    }
}

impl Element for CountBar {
    type RequestLayoutState = ();
    type PrepaintState = CountBarPrepaintState;

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static std::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, Self::RequestLayoutState) {
        let style = Style {
            size: size(relative(1.0).into(), px(12.0).into()),
            ..Default::default()
        };
        (window.request_layout(style, [], cx), ())
    }

    fn prepaint(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _layout: &mut Self::RequestLayoutState,
        window: &mut Window,
        _cx: &mut App,
    ) -> Self::PrepaintState {
        let fraction = self.count.clamp(0, COUNT_BAR_MAX) as f32 / COUNT_BAR_MAX as f32;

        CountBarPrepaintState {
            filled_width: bounds.size.width * fraction,
            hitbox: window.insert_hitbox(bounds, HitboxBehavior::Normal),
        }
    }

    fn paint(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _layout: &mut Self::RequestLayoutState,
        state: &mut Self::PrepaintState,
        window: &mut Window,
        _cx: &mut App,
    ) {
        window.paint_quad(fill(bounds, solid_background(rgb(0x475569))));

        if state.filled_width > Pixels::ZERO {
            let filled_bounds = Bounds {
                origin: bounds.origin,
                size: size(state.filled_width, bounds.size.height),
            };
            window.paint_quad(fill(filled_bounds, solid_background(rgb(0x60a5fa))));
        }

        let hitbox_id = state.hitbox.id;
        let counter = self.counter.clone();
        window.on_mouse_event(move |event: &MouseDownEvent, phase, window, cx| {
            if phase != DispatchPhase::Capture || event.button != MouseButton::Left {
                return;
            }

            let started_on_bar = hitbox_id.is_hovered(window);
            let _ = counter.update(cx, |counter, cx| {
                counter.dragging_bar = started_on_bar;
                if started_on_bar {
                    counter.set_count_from_bar(bounds, event.position.x, cx);
                }
            });
        });

        let counter = self.counter.clone();
        window.on_mouse_event(move |event: &MouseMoveEvent, phase, _window, cx| {
            if phase != DispatchPhase::Bubble || !event.dragging() {
                return;
            }

            let _ = counter.update(cx, |counter, cx| {
                if counter.dragging_bar {
                    counter.set_count_from_bar(bounds, event.position.x, cx);
                }
            });
        });

        // 在捕获阶段结束拖动，以免别的元素先拦下松手事件。
        let counter = self.counter.clone();
        window.on_mouse_event(move |event: &MouseUpEvent, phase, _window, cx| {
            if phase == DispatchPhase::Capture && event.button == MouseButton::Left {
                let _ = counter.update(cx, |counter, _cx| {
                    counter.dragging_bar = false;
                });
            }
        });
    }
}

struct Counter {
    count: i32,
    // 计数条会随重绘重新创建，拖动状态需要跨帧保留。
    dragging_bar: bool,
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
            dragging_bar: false,
            loading: false,
            buttons,
            focus_handle: cx.focus_handle(),
            _load_task: None,
        }
    }

    fn set_count_from_bar(&mut self, bounds: Bounds<Pixels>, x: Pixels, cx: &mut Context<Self>) {
        let width = bounds.size.width;
        if width <= Pixels::ZERO {
            return;
        }

        // 鼠标拖过左右边缘时，计数停在最近的一端。
        let fraction = ((x - bounds.origin.x) / width).clamp(0.0, 1.0);
        let count = (fraction * COUNT_BAR_MAX as f32).round() as i32;
        if self.count != count {
            self.count = count;
            cx.notify();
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
                            .child(format!("{}", self.count))
                            .child(CountBar {
                                count: self.count,
                                counter: cx.weak_entity(),
                            }),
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
                                rgb(0x475569)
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
