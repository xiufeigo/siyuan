#![windows_subsystem = "windows"]

fn main() {
    let demo = std::env::args().any(|arg| arg == "--scene" || arg.starts_with("--scene="));
    if demo {
        siyuan_editor::demo::run();
        return;
    }
    // 顶栏收起后页签带高 42。窗口按钮由界面自己画，避免再叠一层系统标题栏。
    rune::App::new(siyuan_ui::spec())
        .titlebar(rune::Titlebar::new(42.0).controls(false).own_frame(true))
        .run();
}
