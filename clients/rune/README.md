# Rune 壳

桌面和 Android 共用 `siyuan-ui` 的界面规格。当前是迁移骨架：窗口里显示一段占位文字，主题和图标数据已从旧壳迁入，后续文档树、编辑区和面板会在 `crates/ui` 中实现。

## 布局

```text
crates/kernel-client  内核 HTTP、WebSocket 和认证客户端
crates/model          文档、块和事务投影模型
crates/editor         块编辑、IME、选区和撤销桥接
crates/ui             共享界面、主题和图标规格
crates/testkit        无头 Runtime 封装与官方几何断言
desktop               Windows 桌面入口
android               Android 入口和宿主清单
scripts               依赖钉定检查与 APK 打包脚本
```

这一版不读取内核 `data/` 目录，也不替换现有 Electron 桌面或 Android 工程。

## 跑桌面

在 `clients/rune` 下执行：

```sh
cargo run -p siyuan-rune
```

Windows 使用 rustup 默认的 MSVC 目标 `x86_64-pc-windows-msvc`，不需要 MinGW。Linux 桌面构建需要 `libxkbcommon-dev` 和 `libwayland-dev`。

## 打 Android 包

主机需要 Android SDK、NDK、`kotlinc` 和 `keytool`。脚本读取 `Cargo.toml` 里的 Rune rev，下载对应版本 Kotlin 宿主，再打 APK。发布版文件名带 `VERSION` 中的版本号。

```sh
scripts/android-apk.sh --abi arm64-v8a
scripts/android-apk.sh --release --abi arm64-v8a
```

APK 输出到 `target/android/siyuan-rune-android/<abi>/`。Windows 发布包在 `clients/rune` 下执行 `cargo build --release -p siyuan-rune`，默认目标为 MSVC。

## 检查

```sh
python3 scripts/check_pins.py
cargo check -p siyuan-rune
cargo check -p siyuan-rune-android --target aarch64-linux-android
cargo check -p siyuan-rune-android --target x86_64-linux-android
cargo test
```

`check_pins.py` 要求工作区 Rune 依赖和每条 `[patch.crates-io]` 使用同一个 rev，且 patch 名单与上游根清单一致。`crates/testkit` 保存官方几何黄金值及 `find`、`tap`、`presented` 断言辅助函数。Android 目标检查还需要 NDK 提供的目标 clang，用于 `blake3` 等依赖的 C 构建。

## 当前边界

`crates/kernel-client` 已实现 HTTP API、会话认证、WebSocket 事件流和 ready 握手的 MVP，但尚未接入桌面或 Android UI。当前窗口仍显示占位内容；`.sy` 文件读写继续由 Go 内核负责，客户端不直接解析或改写工作区文件。块编辑、同步和加密笔记本尚未接入。
