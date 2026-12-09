//! 桌面/Android 可嵌入的单块编辑演示，也供 --snap 验证 preedit 渲染。

use rune::tok::{self, TextStyle};
use rune::{App, AppSpec, Color, Cx, El, Ime, KeyEvent, Tx, col, el, text, text_input};

use crate::BlockEdit;

#[derive(Debug)]
pub struct DemoState {
    block: BlockEdit,
    focused: bool,
    focus_requested: bool,
}

impl DemoState {
    pub fn new(scene_ime: bool) -> Self {
        let mut block = BlockEdit::new(if scene_ime {
            "块内文本
第二行"
        } else {
            ""
        });
        if scene_ime {
            block.ime(&Ime::Preedit("你好".into(), None, Vec::new()), 0.0);
        }
        Self {
            block,
            focused: true,
            focus_requested: false,
        }
    }
}

/// 最小单块视图：外层持有键盘焦点，内建 text_input 只读克隆负责文字、光标和 preedit 下划线。
pub fn view(state: &DemoState, cx: &mut Cx<DemoState>) -> El {
    let theme = tok::theme(cx.system_dark());
    let mut rendered = state.block.text_edit().clone();
    rendered.focused = state.focused;
    let field = text_input(&rendered, TextStyle::new(18.0, 400.0).mono().lh(28.0))
        .key("block-text")
        .w_full()
        .min_h(140.0)
        .padding(16.0)
        .focusable(false)
        .caret_blink(false);
    // 演示用等宽字体按显式换行定位焦点光标；preedit 的下划线仍由内建 text_input 绘制。
    let caret = state.focused.then(|| {
        let (display, _) = rendered.display();
        let mut at = rendered.focus.min(rendered.text.len());
        if let Some((preedit, _)) = rendered.preedit() {
            at += preedit.len();
        }
        let at = display.floor_char_boundary(at.min(display.len()));
        let line_start = display[..at].rfind('\n').map_or(0, |index| index + 1);
        let line = display[..at].bytes().filter(|byte| *byte == b'\n').count();
        let columns = display[line_start..at]
            .chars()
            .map(|ch| if is_wide(ch) { 2.0 } else { 1.0 })
            .sum::<f32>();
        el().key("focus-caret")
            .absolute(18.0 + columns * 10.8, 18.0 + line as f32 * 28.0)
            .w(2.0)
            .h(24.0)
            .fill(theme.text)
            .ime_cursor()
    });
    col()
        .w_full()
        .h_full()
        .padding(32.0)
        .gap(16.0)
        .fill(theme.bg)
        .child(
            text("单块文本编辑 spike")
                .font(TextStyle::new(22.0, 600.0))
                .color(theme.text),
        )
        .child(
            text("点击编辑；中文输入法候选窗跟随光标；Ctrl+Z / Ctrl+Y 按事务撤销重做")
                .font(TextStyle::new(13.0, 400.0))
                .color(theme.text_secondary),
        )
        .child(
            el().key("block-editor")
                .w_full()
                .min_h(180.0)
                .focusable(true)
                .focus_on_press()
                .border(
                    1.0,
                    if state.focused {
                        theme.text
                    } else {
                        Color::WHITE.alpha(0.16)
                    },
                )
                .radius(8.0)
                .fill(theme.card)
                .on_focus_change(|state: &mut DemoState, focused, _| {
                    state.focused = focused;
                    if !focused {
                        state.block.cancel_composition();
                    }
                })
                .on_key(|state: &mut DemoState, key: &KeyEvent, tx: &mut Tx| {
                    state.block.key(key, tx.clock());
                    true
                })
                .child(el().w_full().min_h(140.0).child(field).children(caret)),
        )
        .child(
            text(format!(
                "事务 {} · preedit {}",
                state.block.transaction_len(),
                if state.block.is_composing() {
                    "开启"
                } else {
                    "关闭"
                }
            ))
            .font(TextStyle::new(12.0, 400.0))
            .color(theme.text_secondary),
        )
}

fn is_wide(ch: char) -> bool {
    matches!(ch as u32, 0x1100..=0x115F | 0x2E80..=0xA4CF | 0xAC00..=0xD7A3 | 0xF900..=0xFAFF | 0xFE10..=0xFE19 | 0xFE30..=0xFE6F | 0xFF00..=0xFF60 | 0xFFE0..=0xFFE6 | 0x20000..=0x3FFFD)
}

fn poll(state: &mut DemoState, now: f64, tx: &mut Tx) -> bool {
    state.block.flush_typing(now);
    if !state.focus_requested {
        tx.focus_when_shown("block-editor", false);
        state.focus_requested = true;
    }
    false
}

fn on_ime(state: &mut DemoState, event: &Ime, tx: &mut Tx) -> bool {
    if !state.focused {
        return false;
    }
    state.block.ime(event, tx.clock());
    true
}

/// 桌面入口调用；--scene ime 的初始帧展示中文 preedit、焦点光标和下划线。
pub fn run() {
    fn ime_scene(state: &mut DemoState) {
        let focused = state.focused;
        let focus_requested = state.focus_requested;
        *state = DemoState::new(true);
        state.focused = focused;
        state.focus_requested = focus_requested;
    }
    fn edit_scene(state: &mut DemoState) {
        let focused = state.focused;
        let focus_requested = state.focus_requested;
        *state = DemoState::new(false);
        state.focused = focused;
        state.focus_requested = focus_requested;
    }
    type SceneEntry = (&'static str, fn(&mut DemoState));
    static SCENES: &[SceneEntry] = &[("ime", ime_scene), ("edit", edit_scene)];
    let mut app = App::new(AppSpec::<DemoState> {
        scenes: SCENES,
        poll: Some(poll),
        ..AppSpec::new(
            "思源 Rune - 单块编辑",
            (800.0, 600.0),
            || DemoState::new(false),
            view,
        )
    });
    app = app.on_ime(on_ime);
    app.run();
}

#[cfg(test)]
mod tests {
    use super::*;
    use rune::{Key, Mods};
    use siyuan_testkit::{find, key, runtime, tap, type_ascii};

    #[test]
    fn headless_demo_focuses_and_accepts_ascii_through_rune_runtime() {
        let mut rt = runtime(DemoState::new(false), view, (800.0, 600.0));
        assert!(find(&rt, "block-editor").is_some(), "编辑框必须可命中");
        tap(&mut rt, "block-editor");
        type_ascii(&mut rt, "hello");
        assert_eq!(
            rt.state.block.text(),
            "hello",
            "Runtime 按键必须进入 BlockEdit"
        );
        assert_eq!(rt.state.block.transaction_len(), 1, "无头帧间隔小于 600ms");
        key(
            &mut rt,
            Key::Command('z'),
            Mods {
                cmd: true,
                ..Mods::default()
            },
        );
        assert_eq!(rt.state.block.text(), "", "视图快捷键必须走事务级 undo");
    }

    #[test]
    fn ime_scene_renders_multiline_preedit_and_focus_caret() {
        let rt = runtime(DemoState::new(true), view, (800.0, 600.0));
        assert_eq!(
            rt.state.block.text(),
            "块内文本
第二行",
            "preedit 不污染正文"
        );
        assert_eq!(
            rt.state.block.text_edit().preedit().map(|(text, _)| text),
            Some("你好")
        );
        assert!(rt.state.focused, "演示场景必须显示焦点光标");
        assert!(
            find(&rt, "block-text").is_some(),
            "内建 text_input 必须挂载"
        );
        assert!(find(&rt, "focus-caret").is_some(), "焦点光标必须可见");
        assert_eq!(
            rt.ime_area.map(|rect| (rect[2], rect[3])),
            Some((2.0, 24.0)),
            "候选窗必须锚定焦点光标"
        );
    }
}
