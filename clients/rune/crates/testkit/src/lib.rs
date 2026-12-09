#![forbid(unsafe_code)]

//! 无头界面测试基架和官方外观几何黄金值。

use rune::{Cx, El, Env, Runtime};

/// 官方默认布局断点。来源：旧测试 narrow_window_opens_a_doc_and_escape_returns_to_the_library。
pub const SPLIT_MIN_WIDTH: f32 = 720.0;
/// 官方 CSS 变量 --b3-ui-dock-width。来源：旧测试 desktop_chrome_uses_the_official_metrics。
pub const DOCK_WIDTH: f32 = 42.0;
/// 官方 dock 项高度。来源：decisions.tsv 2026-12-06T06:02:05Z。
pub const DOCK_ITEM_HEIGHT: f32 = 40.0;
/// 官方 dock 图标尺寸。来源：decisions.tsv 2026-12-06T06:02:05Z。
pub const DOCK_ICON_SIZE: f32 = 26.0;
/// 官方 CSS 变量 --b3-ui-panel-height。来源：旧测试 desktop_chrome_uses_the_official_metrics。
pub const TOP_BAND_HEIGHT: f32 = 42.0;
/// 官方 CSS 变量 --b3-ui-status-height。来源：旧测试 desktop_chrome_uses_the_official_metrics。
pub const STATUS_BAR_HEIGHT: f32 = 32.0;
/// 空布局文档树宽度。来源：旧测试 desktop_chrome_uses_the_official_metrics 的 library[2]。
pub const FILE_TREE_WIDTH: f32 = 232.0;
/// 官方 CSS 变量 --b3-layout-space。来源：旧测试 desktop_chrome_uses_the_official_metrics 的页签 x。
pub const LAYOUT_GAP: f32 = 4.0;
/// 页签左边界：停靠栏、文档树和间距之和。来源：旧测试 desktop_chrome_uses_the_official_metrics。
pub const TAB_X: f32 = DOCK_WIDTH + FILE_TREE_WIDTH + LAYOUT_GAP;
/// 官方 CSS 变量 --mobile-topbar-height 和 --mobile-bottom-bar-height。
/// 来源：旧测试 phone_bars_use_the_official_height。
pub const MOBILE_BAR_HEIGHT: f32 = 48.0;
/// 手机底栏六格总宽。来源：旧测试 phone_bars_use_the_official_height 的 bar[2]。
pub const MOBILE_BOTTOM_BAR_WIDTH: f32 = MOBILE_BAR_HEIGHT * 6.0;
/// 官方 CSS 变量 --b3-ui-list-height。
pub const DESKTOP_LIST_ROW_HEIGHT: f32 = 28.0;
/// 手机文档列表行高。来源：旧测试 phone_bars_use_the_official_height 的 doc[3] 下限。
pub const MOBILE_LIST_ROW_HEIGHT: f32 = 40.0;

/// 创建并绘制首帧的无头运行时。
pub fn runtime<S>(state: S, view: fn(&S, &mut Cx<S>) -> El, size: (f32, f32)) -> Runtime<S>
where
    S: 'static,
{
    let mut runtime = Runtime::new(state, view, size, Env::new(true, 2.0));
    runtime.frame(0.0);
    runtime
}

/// 查找元素的命中点。
pub fn find<S>(runtime: &Runtime<S>, key: &str) -> Option<(f32, f32)> {
    runtime.find(key)
}

/// 在元素中心点击并推进一帧。
pub fn tap<S>(runtime: &mut Runtime<S>, key: &str) {
    let (x, y) = find(runtime, key).unwrap_or_else(|| panic!("missing {key}"));
    runtime.pointer_down(x, y);
    runtime.pointer_up(x, y);
    runtime.frame(1.0 / 60.0);
}

/// 注入一个逻辑按键并推进一帧，包括 Ctrl/Cmd+Z 等编辑命令。
pub fn key<S>(runtime: &mut Runtime<S>, key: rune::Key, mods: rune::Mods) {
    runtime.key(rune::KeyEvent { key, mods });
    runtime.frame(1.0 / 60.0);
}

/// 注入普通文本按键并推进一帧。
pub fn type_ascii<S>(runtime: &mut Runtime<S>, text: &str) {
    for ch in text.chars() {
        key(
            runtime,
            rune::Key::Text(ch.to_string()),
            rune::Mods::default(),
        );
    }
}

/// 注入平台 IME 事件并推进一帧；Runtime 已公开提供该通道，无需模拟原生输入法。
pub fn ime<S>(runtime: &mut Runtime<S>, event: rune::Ime) {
    runtime.ime(event);
    runtime.frame(1.0 / 60.0);
}

/// 读取元素已呈现的布局框，顺序为 x、y、宽、高。
pub fn presented_box<S>(runtime: &Runtime<S>, key: &str) -> [f32; 4] {
    runtime
        .presented(key)
        .unwrap_or_else(|| panic!("missing {key}"))
        .0
}

/// 沿用旧测试的 1 点容差比较浮点数。
pub fn assert_near(actual: f32, expected: f32, context: &str) {
    assert!(
        (actual - expected).abs() < 1.0,
        "{context}: expected {expected}, got {actual}"
    );
}

pub fn assert_width(actual: f32, expected: f32, context: &str) {
    assert_near(actual, expected, context);
}

pub fn assert_height(actual: f32, expected: f32, context: &str) {
    assert_near(actual, expected, context);
}

pub fn assert_x(actual: f32, expected: f32, context: &str) {
    assert_near(actual, expected, context);
}

pub fn assert_y(actual: f32, expected: f32, context: &str) {
    assert_near(actual, expected, context);
}

pub fn assert_same_y(left: [f32; 4], right: [f32; 4], context: &str) {
    assert_y(left[1], right[1], context);
}

pub fn assert_same_bottom(left: [f32; 4], right: [f32; 4], context: &str) {
    assert_near(left[1] + left[3], right[1] + right[3], context);
}

#[cfg(test)]
mod tests {
    use super::*;
    use rune::{TextEdit, col, el, row};

    fn fixture(_: &bool, _: &mut Cx<bool>) -> El {
        col()
            .w_full()
            .h_full()
            .child(
                row()
                    .w_full()
                    .child(el().key("dock").w(DOCK_WIDTH).h(TOP_BAND_HEIGHT))
                    .child(el().key("library").w(FILE_TREE_WIDTH).h(TOP_BAND_HEIGHT))
                    .child(el().w(LAYOUT_GAP).h(TOP_BAND_HEIGHT))
                    .child(el().key("tab").grow(1.0).h(TOP_BAND_HEIGHT))
                    .child(el().key("status").w_full().h(STATUS_BAR_HEIGHT)),
            )
            .child(
                el().key("tap")
                    .w(MOBILE_BAR_HEIGHT)
                    .h(MOBILE_BAR_HEIGHT)
                    .focusable(true)
                    .on_press(|state: &mut bool| *state = true),
            )
    }

    #[test]
    fn headless_helpers_find_tap_and_present() {
        let mut runtime = runtime(false, fixture, (1100.0, 720.0));
        assert!(find(&runtime, "library").is_some());
        let library = presented_box(&runtime, "library");
        assert_width(library[2], FILE_TREE_WIDTH, "library width");
        assert_height(library[3], TOP_BAND_HEIGHT, "library height");
        let tab = presented_box(&runtime, "tab");
        assert_x(tab[0], TAB_X, "tab x");
        tap(&mut runtime, "tap");
        assert!(runtime.state);
    }

    fn text_field(state: &TextEdit, _: &mut Cx<TextEdit>) -> El {
        rune::text_input(state, rune::TextStyle::new(16.0, 400.0))
            .key("field")
            .w_full()
            .h(80.0)
            .on_edit(|state: &mut TextEdit| state)
    }

    #[test]
    fn runtime_injects_ime_preedit_commit_and_undo() {
        let mut field = rune::TextEdit::new("");
        field.focused = true;
        let mut rt = runtime(field, text_field, (320.0, 120.0));
        ime(&mut rt, rune::Ime::Preedit("ni".into(), None, Vec::new()));
        assert_eq!(rt.state.text, "", "无头 Runtime 的 preedit 不写正文");
        assert_eq!(rt.state.preedit().map(|(text, _)| text), Some("ni"));
        ime(&mut rt, rune::Ime::Preedit("你好".into(), None, Vec::new()));
        ime(&mut rt, rune::Ime::Commit("你好".into()));
        assert_eq!(rt.state.text, "你好", "Runtime::ime 可无头提交中文");
        assert_eq!(rt.state.preedit(), None);
        key(
            &mut rt,
            rune::Key::Command('z'),
            rune::Mods {
                cmd: true,
                ..rune::Mods::default()
            },
        );
        assert_eq!(rt.state.text, "", "内建字段撤销必须移除整次中文提交");
    }

    #[test]
    fn geometry_constants_keep_the_official_golden_values() {
        assert_eq!(SPLIT_MIN_WIDTH, 720.0);
        assert_eq!(DOCK_WIDTH, 42.0);
        assert_eq!(DOCK_ITEM_HEIGHT, 40.0);
        assert_eq!(DOCK_ICON_SIZE, 26.0);
        assert_eq!(TOP_BAND_HEIGHT, 42.0);
        assert_eq!(STATUS_BAR_HEIGHT, 32.0);
        assert_eq!(FILE_TREE_WIDTH, 232.0);
        assert_eq!(TAB_X, 278.0);
        assert_eq!(MOBILE_BAR_HEIGHT, 48.0);
        assert_eq!(MOBILE_BOTTOM_BAR_WIDTH, 288.0);
        assert_eq!(DESKTOP_LIST_ROW_HEIGHT, 28.0);
        assert_eq!(MOBILE_LIST_ROW_HEIGHT, 40.0);
    }
}
