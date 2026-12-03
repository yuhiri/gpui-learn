# GPUI

## 前置条件

- 已安装完整 Xcode（App Store 或 developer.apple.com），并至少启动过一次
- Rust 工具链（`rustup`）

## 1. 切换命令行工具到 Xcode

```bash
sudo xcode-select --switch /Applications/Xcode.app/Contents/Developer
```

## 2. 下载 Metal 工具链

Xcode 26 起 Metal 编译器是独立组件，必须单独下载：

```bash
xcodebuild -downloadComponent MetalToolchain
```

验证：

```bash
xcrun metal --version
# 应输出 Apple metal version ...
```

## 3. 添加依赖

```bash
cargo add gpui@0.2.2
```

## 4. 运行

```bash
cargo run
```

## 备选：不装 Xcode

如果不想装完整 Xcode，改用运行时编译着色器：

```toml
gpui = { version = "0.2.2", features = ["runtime_shaders"] }
```

这样跳过第 1、2 步，构建期不再调用 `metal` 工具。
