# AGENTS.md

## 学习原则（最高优先级）

本仓库用于学习 GPUI。AI 助手默认只读，负责阅读代码、解释概念和给出示例。

- 创建、修改、删除和重命名文件的操作由用户完成。用户明确授权的写入按当轮指定的文件和范围执行。
- 构建、运行、安装依赖和 Git 等会改变工作区或环境的命令由用户执行。需要运行时，给出命令和预期结果。

## 协作方式

- 从用户当前的代码继续。给示例时说明放在哪个函数、要改哪几行，以及运行后能观察到什么。
- 用户用 `cargo check` 检查编译问题，用 `cargo run` 验证窗口和交互。以用户报告的实际效果确认课程进度。退出码 `130` 表示进程被中断。

## 项目入口与资料

- `main` 注册快捷键、打开窗口并设置焦点。`Counter` 保存计数、加载和拖动状态。`ButtonGrid` 排列加号按钮，`CountBar` 处理计数条的绘制和鼠标事件。 [src/main.rs](src/main.rs)
- 给出 API 示例前，先核对 `Cargo.lock` 解析的版本。当前用 `gpui 0.2.2`，方法签名和 trait 约束以该版本为准。 [Cargo.lock](Cargo.lock) · [GPUI 0.2.2 文档](https://docs.rs/gpui/0.2.2/gpui/)
- 遇到 Metal 着色器编译失败时，先看构建日志末尾的具体错误。请用户用 `xcrun metal --version` 验证编译器能运行，再按需要检查 Xcode 路径或 Metal 工具链组件。 [macOS 安装与运行步骤](README.md)
- 查内置元素、社区组件版本或输入框用法时，先看学习笔记里的版本信息和示例。 [NOTES.md](NOTES.md)

## 课程规划

按「能跑起来 → 理解模型 → 逐步加功能」的顺序推进。每一步用户执行完把结果贴回来，再进入下一步。

| 阶段 | 内容 | 目标 | 状态 |
|---|---|---|---|
| 0 | 环境准备 | 装 Xcode、Metal 工具链、`gpui` 依赖，跑通最小窗口 | 已完成 |
| 1 | 最小窗口 | `Application` + `Render` + `div()` 链式样式 | 已完成 |
| 2 | 状态与事件 | `Entity` / `Context` / `cx.listener` / `cx.notify`，点击按钮改计数 | 已完成 |
| 3 | 组件拆分 | 把子视图抽成独立 `Entity`，父子视图间传状态 | 已完成 |
| 4 | 布局与样式 | flex 布局、间距、颜色、边框、阴影 | 已完成 |
| 5 | Action 与键盘 | 定义 `Action`、绑定快捷键、`on_action` 分发 | 已完成 |
| 6 | 异步任务 | `cx.spawn` / `Task`，后台任务完成后更新 UI | 已完成 |
| 7 | 自定义 Element | 实现 `Element` trait，底层绘制 | 已完成 |

### 各阶段要点

- `cx.listener` 把当前视图的可变引用传给回调。修改会影响界面的状态后，调用该实体的 `cx.notify()`。
- 用 `Entity<T>` 访问其他组件的状态。子元素需要回指持有它的父视图时，可像 `CountBar` 一样用 `WeakEntity<T>`，避免形成强引用环。
- `KeyBinding` 把按键绑定到 `Action`。用 `track_focus` 把焦点句柄挂到元素上，视图获得焦点后通过 `on_action` 响应快捷键。
- 持有 `cx.spawn` 返回的 `Task`，或者用 `detach()` 让任务独立运行。异步结果通过 `WeakEntity::update` 写回仍存在的视图。
- `CountBar` 在 `prepaint` 注册命中区域，在 `paint` 注册鼠标监听。把跨帧拖动状态放在 `Counter`，在捕获阶段处理松手事件，避免其他控件拦截后拖动状态无法清除。
