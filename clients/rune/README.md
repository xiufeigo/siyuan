# Rune 壳

桌面和 Android 共用这一份界面，尺寸跟官方默认外观对齐。宽窗口是收起顶栏后的页签带：高 42 的灰色顶带里放页签和工具按钮，文档树和白色正文从同一高度开始。文档树宽 232，两侧图标栏宽 42，底栏高 32，正文列圆角 12。窄窗口是手机壳：顶栏高 48，底栏六个按钮共宽 288。进程里有一个笔记本、文档列表和段落。

这一版不读内核的 `data/` 目录，也不替换现有的 Electron 桌面或 Android 工程。

## 跑桌面

在 `clients/rune` 下执行：

```sh
cargo run -p siyuan-rune
```

Windows 用 rustup 的 MSVC 目标 `x86_64-pc-windows-msvc`。在 Linux 上可以先做类型检查：`cargo check -p siyuan-rune --target x86_64-pc-windows-gnu`，主机需要 MinGW 的 `x86_64-w64-mingw32-gcc`。Linux 桌面构建需要 `libxkbcommon-dev` 和 `libwayland-dev`。

无窗口出图：

```sh
cargo run -p siyuan-rune -- --snap desktop.png --size 1100x720
cargo run -p siyuan-rune -- --snap phone.png --size 360x800 --scene open
```

分界是 720 点。宽于它时并排。窄于它时一次只显示文档树或正文，底栏的返回键回到文档树。Android 系统返回键在正文页留在应用内，在文档树页交给系统退出。段落里按 Enter 写入下一块。

## 打 Android 包

主机需要 Android SDK、NDK、`kotlinc` 和 `keytool`。下面的脚本读取 `Cargo.toml` 里的 Rune rev，下载该 rev 的 `dev.rune` Kotlin 宿主，再打 APK。发布版加上 `--release`，文件名带 `VERSION` 里的版本号。

```sh
scripts/android-apk.sh --abi arm64-v8a
scripts/android-apk.sh --release --abi arm64-v8a
```

APK 在 `target/android/siyuan-rune-android/<abi>/`。Android 应用 id 是 `org.b3log.siyuan.rune`，安装包文件名是 `siyuan-rune-<version>`。当前发布版本是 `0.1.0.1-rune`。Windows 发布包在 `clients/rune` 下执行 `cargo build --release -p siyuan-rune --target x86_64-pc-windows-gnu`，产物再命名为 `siyuan-rune-<version>-win.exe`。

## 检查

```sh
python3 scripts/check_pins.py
cargo test -p siyuan-shell
```

`check_pins.py` 要求工作区里的 Rune 依赖和每一条 `[patch.crates-io]` 使用同一个 rev，并且 patch 名单与这份壳记录的上游名单一致。

## 还没有的部分

- Go 内核的 HTTP API
- `.sy` 文件的读写
- 块编辑、同步和加密笔记本
