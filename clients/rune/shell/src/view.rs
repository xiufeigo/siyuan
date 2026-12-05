use crate::model::{App, DocId, Pane};
use rune::tok::{self, Theme, type_};
use rune::{AppSpec, Cx, El, Key, KeyEvent, ScrollSpec, Tx, col, row, text, text_input};

/// 窄于这个宽度时只显示资料库或正文。宽窗口并排，手机和 Windows 用同一条规则。
const SPLIT_MIN_WIDTH: f32 = 720.0;
const CONTROL_H: f32 = 48.0;

pub fn spec() -> AppSpec<App> {
    AppSpec {
        on_key: Some(on_key),
        scenes: &[("open", |app| app.open(DocId(1)))],
        ..AppSpec::new("思源", (1100.0, 720.0), App::sample, view)
    }
}

/// Android 的系统返回键会变成 Escape。只有窄窗口的正文页消费它。
/// 宽窗口不消费，返回栈保持打开的文档，窗口变窄后正文还在。
fn on_key(app: &mut App, event: &KeyEvent, _: &mut Tx) -> bool {
    let narrow = app.width() > 0.0 && app.width() < SPLIT_MIN_WIDTH;
    if event.key == Key::Escape && narrow && app.pane == Pane::Document {
        app.back();
        true
    } else {
        false
    }
}

fn view(app: &App, cx: &mut Cx<App>) -> El {
    let dark = cx.system_dark();
    let theme = tok::theme(dark);
    let [top, right, bottom, left] = cx.safe_area();
    let bottom = bottom.max(cx.keyboard_inset());
    let (width, _) = cx.window_size();
    app.note_width(width);
    let narrow = width < SPLIT_MIN_WIDTH;
    let body = if narrow {
        if app.pane == Pane::Document {
            editor(app, &theme, dark, true)
        } else {
            library(app, &theme, dark)
        }
    } else {
        row()
            .key("split")
            .w_full()
            .h_full()
            .child(library(app, &theme, dark).w(280.0).h_full())
            .child(
                editor(app, &theme, dark, false)
                    .grow(1.0)
                    .min_w(0.0)
                    .h_full(),
            )
    };
    col()
        .key("root")
        .w_full()
        .h_full()
        .pt(top)
        .pr(right)
        .pb(bottom)
        .pl(left)
        .fill(theme.bg)
        .child(body.grow(1.0).min_h(0.0))
}

fn library(app: &App, theme: &Theme, dark: bool) -> El {
    let notebook = app
        .notebooks
        .iter()
        .find(|item| item.id == app.selected)
        .expect("selected notebook");
    let mut docs = col().key("docs").gap(4.0);
    for doc in &notebook.docs {
        let id = doc.id;
        let title = text(doc.title.clone())
            .font(type_::BODY)
            .color(if app.open_doc == Some(id) {
                tok::accent(0, dark)
            } else {
                theme.text
            })
            .truncate();
        docs = docs.child(
            row()
                .key(format!("doc-{}", id.0))
                .h(CONTROL_H)
                .focusable(true)
                .px(12.0)
                .center_y()
                .radius(8.0)
                .fill(theme.card)
                .on_press(move |state: &mut App| state.open(id))
                .child(title),
        );
    }
    col()
        .key("library")
        .w_full()
        .h_full()
        .padding(16.0)
        .gap(12.0)
        .child(text("思源").font(type_::TITLE).color(theme.text))
        .child(
            text(notebook.name.clone())
                .key("notebook-name")
                .font(type_::LABEL)
                .color(theme.text_secondary),
        )
        .child(docs.scroll(ScrollSpec::default()).grow(1.0).min_h(0.0))
        .child(action(
            "new-doc",
            "新建文档",
            tok::accent(0, dark),
            |state| state.new_doc(),
        ))
}

fn editor(app: &App, theme: &Theme, dark: bool, show_back: bool) -> El {
    let opened = app.open_doc.and_then(|id| app.doc(id)).map(|doc| {
        (
            doc.title.clone(),
            doc.blocks
                .iter()
                .map(|block| (block.id.0, block.text.clone()))
                .collect::<Vec<_>>(),
        )
    });
    let mut column = col()
        .key("editor")
        .w_full()
        .h_full()
        .padding(16.0)
        .gap(12.0);
    if show_back {
        column = column.child(action("back", "返回", tok::accent(0, dark), |state| {
            state.back()
        }));
    }
    let Some((title, blocks)) = opened else {
        return column.child(
            text("选择一篇文档")
                .key("empty")
                .font(type_::BODY)
                .color(theme.text_secondary),
        );
    };
    let mut list = col().key("blocks").gap(8.0);
    for (id, body) in blocks {
        list = list.child(
            text(body)
                .key(format!("block-{id}"))
                .font(type_::BODY)
                .color(theme.text),
        );
    }
    column
        .child(
            text(title)
                .key("doc-title")
                .font(type_::TITLE)
                .color(theme.text),
        )
        .child(list.scroll(ScrollSpec::default()).grow(1.0).min_h(0.0))
        .child(composer(app, theme, dark))
}

fn composer(app: &App, theme: &Theme, dark: bool) -> El {
    row()
        .key("composer")
        .w_full()
        .gap(12.0)
        .center_y()
        .child(
            text_input(&app.draft, type_::BODY)
                .key("draft")
                .label("段落")
                .placeholder("写一段，然后记下来", theme.text_secondary)
                .color(theme.text)
                .grow(1.0)
                .h(CONTROL_H)
                .padding(12.0)
                .radius(10.0)
                .fill(theme.card)
                .single_line()
                .on_edit(|state: &mut App| &mut state.draft)
                .on_submit(|state: &mut App, _: &mut Tx| state.commit_draft()),
        )
        .child(action("commit", "记下", tok::accent(0, dark), |state| {
            state.commit_draft()
        }))
}

fn action(key: &str, label: &str, color: rune::Color, on_press: impl Fn(&mut App) + 'static) -> El {
    row()
        .key(key)
        .h(CONTROL_H)
        .min_w(CONTROL_H)
        .center_y()
        .focusable(true)
        .on_press(on_press)
        .child(text(label).font(type_::LABEL).color(color))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::DocId;
    use rune::{Env, Runtime};

    fn runtime(size: (f32, f32)) -> Runtime<App> {
        let mut runtime = Runtime::new(App::sample(), view, size, Env::new(true, 2.0));
        runtime.on_key = spec().on_key;
        runtime.frame(0.0);
        runtime
    }

    fn tap(runtime: &mut Runtime<App>, key: &str) {
        let (x, y) = runtime.find(key).unwrap_or_else(|| panic!("missing {key}"));
        runtime.pointer_down(x, y);
        runtime.pointer_up(x, y);
        runtime.frame(1.0 / 60.0);
    }

    #[test]
    fn wide_window_shows_the_library_and_the_empty_editor() {
        let runtime = runtime((1100.0, 720.0));
        assert!(runtime.find("split").is_some());
        assert!(runtime.find("library").is_some());
        assert!(runtime.find("empty").is_some());
        assert!(runtime.find("back").is_none());
    }

    #[test]
    fn narrow_window_opens_a_doc_and_escape_returns_to_the_library() {
        let mut runtime = runtime((360.0, 800.0));
        assert!(runtime.find("library").is_some());
        assert!(runtime.find("editor").is_none());
        tap(&mut runtime, "doc-1");
        assert_eq!(runtime.state.open_doc, Some(DocId(1)));
        assert!(runtime.find("library").is_none());
        assert!(runtime.find("block-1").is_some());
        assert!(runtime.find("back").is_some());
        runtime.key(KeyEvent {
            key: Key::Escape,
            mods: rune::Mods::default(),
        });
        runtime.frame(1.0 / 60.0);
        assert_eq!(runtime.state.pane, Pane::Library);
        assert!(runtime.find("library").is_some());
        assert!(runtime.find("editor").is_none());
    }

    #[test]
    fn wide_escape_keeps_the_open_document() {
        let mut runtime = runtime((1100.0, 720.0));
        tap(&mut runtime, "doc-1");
        runtime.key(KeyEvent {
            key: Key::Escape,
            mods: rune::Mods::default(),
        });
        runtime.frame(1.0 / 60.0);
        assert_eq!(runtime.state.pane, Pane::Document);
        assert!(runtime.find("library").is_some());
        assert!(runtime.find("block-1").is_some());
    }

    #[test]
    fn press_targets_are_at_least_48_points_tall() {
        let mut runtime = runtime((360.0, 800.0));
        let height = |runtime: &Runtime<App>, key: &str| runtime.presented(key).unwrap().0[3];
        assert!(height(&runtime, "doc-1") >= CONTROL_H);
        assert!(height(&runtime, "new-doc") >= CONTROL_H);
        tap(&mut runtime, "doc-1");
        assert!(height(&runtime, "back") >= CONTROL_H);
        assert!(height(&runtime, "commit") >= CONTROL_H);
        assert!(runtime.presented("commit").unwrap().0[2] >= CONTROL_H);
    }

    #[test]
    fn commit_control_appends_the_draft() {
        let mut runtime = runtime((1100.0, 720.0));
        tap(&mut runtime, "doc-1");
        runtime.state.draft.replace_text("第二段");
        runtime.frame(0.0);
        tap(&mut runtime, "commit");
        assert!(runtime.find("block-3").is_some());
        assert!(runtime.state.draft.text.is_empty());
        assert_eq!(runtime.state.doc(DocId(1)).unwrap().blocks.len(), 2);
    }

    #[test]
    fn new_doc_opens_on_a_phone() {
        let mut runtime = runtime((360.0, 800.0));
        tap(&mut runtime, "new-doc");
        assert!(runtime.find("doc-title").is_some());
        assert!(runtime.find("library").is_none());
        assert_eq!(runtime.state.doc(DocId(3)).unwrap().title, "未命名");
    }
}
