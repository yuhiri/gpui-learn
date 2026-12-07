# GPUI 学习笔记

## 内置元素与社区组件

### GPUI 0.2.2 的内置元素

| 用途 | API |
| --- | --- |
| 容器和布局 | `div()` |
| 图片和 SVG 图标 | `img()`、`svg()` |
| 给不同文字片段设置样式 | `StyledText` |
| 列表 | `list()` 支持不同的行高，`uniform_list()` 用于等高行 |
| 自定义绘制 | `canvas()` 通过回调绘制图形 |

[GPUI 0.2.2 API 文档](https://docs.rs/gpui/0.2.2/gpui/)

### Longbridge 的 `gpui-component`

这个项目用 `gpui 0.2.2`。`gpui-component 0.5.1` 也依赖这个版本。 [依赖声明](https://docs.rs/crate/gpui-component/0.5.1/source/Cargo.toml)

组件库提供 `Button`、`Checkbox`、`Switch`、`Select`、`Dialog` 和 `Table` 等控件。`Slider` 可以做出计数条那样的拖动交互。 [组件目录](https://docs.rs/gpui-component/0.5.1/gpui_component/)

### 输入框

用 `Input` 输入文本，用 `NumberInput` 输入数字。`InputState` 保存文字、光标和选区。 [输入组件文档](https://docs.rs/gpui-component/0.5.1/gpui_component/input/)

1. 启动应用时调用 `gpui_component::init(cx)`，打开窗口时用 `Root::new(view, window, cx)` 包住自己的视图。
2. 构造视图时调用 `cx.new(|cx| InputState::new(window, cx))`。把返回的 `Entity<InputState>` 存到 `input_state` 字段里。
3. 在 `render` 里用 `.child(Input::new(&self.input_state))` 显示输入框。通过 `self.input_state.read(cx).value()` 读取当前文本。 [完整示例](https://github.com/longbridge/gpui-kit/blob/v0.5.1/examples/input/src/main.rs)

自己实现输入框时，可以用 GPUI 的 `EntityInputHandler` 接入系统输入法。GPUI 的 `examples/input.rs` 演示了光标、选区和文本编辑的实现。 [GPUI 官方输入框示例](https://docs.rs/crate/gpui/0.2.2/source/examples/input.rs)
