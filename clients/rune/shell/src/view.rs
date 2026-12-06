use crate::icons;
use crate::model::{App, DocId, DockId, Pane};
use crate::theme::{
    self, Palette, CAPTION_W, DOCK_W, DOC_TITLE, EMPTY_LABEL, GAP, LEFT_TOOLS, LIST_H, MOBILE_BAR,
    MOBILE_LIST_H, PANEL_RADIUS, PROSE, RIGHT_CLUSTER, SPLIT_MIN_WIDTH, STATUS_H, TAB, TOOL_SLOT,
    TOP_BAND, UI, UI_SMALL, WORKSPACE_W,
};
use rune::{
    col, el, icon, row, text, text_input, AppSpec, Color, Cx, El, Icon, Key, KeyEvent, ScrollSpec,
    Tx,
};

pub fn spec() -> AppSpec<App> {
    AppSpec {
        on_key: Some(on_key),
        scenes: &[("open", |app| app.open(DocId(1)))],
        ..AppSpec::new("思源-rune", (1100.0, 720.0), App::sample, view)
    }
}

/// Android 的系统返回键会变成 Escape。只有窄窗口的正文页消费它。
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
    let palette = Palette::from_dark(cx.system_dark());
    let [top, right, bottom, left] = cx.safe_area();
    let bottom = bottom.max(cx.keyboard_inset());
    let (width, _) = cx.window_size();
    app.note_width(width);
    let narrow = width < SPLIT_MIN_WIDTH;
    let body = if narrow {
        phone(app, &palette, bottom)
    } else {
        desktop(app, &palette).pb(bottom)
    };
    body.key("root")
        .w_full()
        .h_full()
        .pt(top)
        .pr(right)
        .pl(left)
}

fn desktop(app: &App, palette: &Palette) -> El {
    let left_w = column_width(app.show_rails, app.left_dock);
    let right_w = column_width(app.show_rails, app.right_dock);
    let mut split = row().key("split").w_full().grow(1.0).min_h(0.0);
    if left_w > 0.0 {
        split = split.child(side_column(app, palette, true, left_w));
    }
    if app.left_dock.is_some() {
        split = split.child(gap());
    }
    split = split.child(center(app, palette).grow(1.0).min_w(0.0));
    if app.right_dock.is_some() {
        split = split.child(gap());
    }
    if right_w > 0.0 {
        split = split.child(side_column(app, palette, false, right_w));
    }
    col()
        .w_full()
        .h_full()
        .fill(palette.body)
        .child(split)
        .child(status(palette))
        .child(left_tools(palette).pin(Some(0.0), Some(0.0), None, None))
        .child(right_tools(palette).pin(None, Some(0.0), Some(0.0), None))
}

fn column_width(rails: bool, panel: Option<DockId>) -> f32 {
    let mut width = if rails { DOCK_W } else { 0.0 };
    if let Some(id) = panel {
        width += id.width();
    }
    width
}

fn gap() -> El {
    el().w(GAP).h_full()
}

fn side_column(app: &App, palette: &Palette, left: bool, width: f32) -> El {
    let mut lower = row().w_full().grow(1.0).min_h(0.0);
    if app.show_rails {
        let ids = if left { left_groups() } else { right_groups() };
        lower = lower.child(rail(app, palette, left, &ids));
    }
    if let Some(id) = if left { app.left_dock } else { app.right_dock } {
        lower = lower.child(dock_panel(app, palette, id).grow(1.0).min_w(0.0));
    }
    col().w(width).h_full().child(el().h(TOP_BAND)).child(lower)
}

fn left_groups() -> [&'static [DockId]; 2] {
    [
        &[DockId::File, DockId::Outline, DockId::Inbox],
        &[DockId::Bookmark, DockId::Tag],
    ]
}

fn right_groups() -> [&'static [DockId]; 2] {
    [
        &[DockId::Agent, DockId::Graph, DockId::GlobalGraph],
        &[DockId::Backlink],
    ]
}

fn rail(app: &App, palette: &Palette, left: bool, groups: &[&'static [DockId]; 2]) -> El {
    let key = if left { "dock-left" } else { "dock-right" };
    col()
        .key(key)
        .w(DOCK_W)
        .h_full()
        .child(rail_group(app, palette, groups[0]))
        .child(dock_split(palette))
        .child(rail_group(app, palette, groups[1]))
        .child(el().grow(1.0))
}

fn rail_group(app: &App, palette: &Palette, ids: &[DockId]) -> El {
    let mut group = col();
    for id in ids {
        group = group.child(dock_button(app, palette, *id));
    }
    group
}

fn dock_split(palette: &Palette) -> El {
    row().w(DOCK_W).h(17.0).center().child(
        el().w(22.0)
            .h(1.0)
            .radius(3.0)
            .fill(palette.on_surface_lighter),
    )
}

fn dock_button(app: &App, palette: &Palette, id: DockId) -> El {
    let open = if id.is_left() {
        app.left_dock == Some(id)
    } else {
        app.right_dock == Some(id)
    };
    let color = if open {
        palette.on_primary
    } else {
        palette.on_surface_light
    };
    let mut face = row().w(26.0).h(26.0).radius(6.0).center();
    if open {
        face = face.fill(palette.primary);
    }
    row()
        .key(format!("dock-{}", id.key()))
        .w(DOCK_W)
        .h(40.0)
        .center()
        .focusable(true)
        .label(id.label())
        .on_press(move |state: &mut App| state.toggle_dock(id))
        .child(face.child(glyph(dock_icon(id), 16.0, color)))
}

fn dock_panel(app: &App, palette: &Palette, id: DockId) -> El {
    let mut panel = col()
        .w(id.width())
        .h_full()
        .radius(PANEL_RADIUS)
        .clip_rounded(PANEL_RADIUS)
        .fill(palette.background);
    if id == DockId::File {
        panel = panel.key("library");
    }
    panel
        .child(panel_title(id.label(), palette))
        .child(if id == DockId::File {
            file_tree(app, palette, LIST_H, true)
        } else {
            col()
                .grow(1.0)
                .padding(16.0)
                .child(text(id.label()).font(UI).color(palette.on_surface))
        })
}

fn panel_title(label: &str, palette: &Palette) -> El {
    row()
        .h(TOP_BAND)
        .px(8.0)
        .center_y()
        .child(text(label).font(UI).color(palette.on_background).truncate())
}

fn file_tree(app: &App, palette: &Palette, list_h: f32, show_closed: bool) -> El {
    let notebook = app
        .notebooks
        .iter()
        .find(|item| item.id == app.selected)
        .expect("selected notebook");
    let mut docs = col().key("docs").pt(2.0);
    docs = docs.child(tree_row(
        palette,
        "notebook",
        &notebook.name,
        list_h,
        false,
        true,
        None,
    ));
    for doc in &notebook.docs {
        let id = doc.id;
        docs = docs.child(tree_row(
            palette,
            &format!("doc-{}", id.0),
            &doc.title,
            list_h,
            app.open_doc == Some(id),
            false,
            Some(id),
        ));
    }
    let mut tree = col()
        .w_full()
        .grow(1.0)
        .min_h(0.0)
        .child(docs.scroll(ScrollSpec::default()).grow(1.0).min_h(0.0));
    if show_closed {
        tree = tree.child(closed_notebooks(palette, list_h));
    }
    tree
}

fn tree_row(
    palette: &Palette,
    key: &str,
    label: &str,
    list_h: f32,
    selected: bool,
    notebook: bool,
    doc: Option<DocId>,
) -> El {
    let mut line = row()
        .key(key)
        .h(list_h)
        .mx(8.0)
        .px(4.0)
        .radius(6.0)
        .center_y()
        .gap(4.0)
        .focusable(doc.is_some());
    if !notebook {
        line = line.pl(22.0);
    }
    if selected {
        line = line.fill(palette.primary_lightest);
    }
    if let Some(id) = doc {
        line = line.on_press(move |state: &mut App| state.open(id));
    }
    let mark = if notebook { &icons::DOWN } else { &icons::FILE };
    line = line.child(glyph(mark, 14.0, palette.on_surface)).child(
        text(label)
            .font(if list_h >= MOBILE_LIST_H { PROSE } else { UI })
            .color(palette.on_background)
            .truncate()
            .grow(1.0)
            .min_w(0.0),
    );
    if notebook {
        line = line.child(
            row()
                .key("new-doc")
                .w(list_h)
                .h(list_h)
                .center()
                .focusable(true)
                .label_static("新建文档")
                .on_press(|state: &mut App| state.new_doc())
                .child(glyph(&icons::ADD, 16.0, palette.on_surface)),
        );
    }
    line
}

fn closed_notebooks(palette: &Palette, list_h: f32) -> El {
    col().child(el().h(1.0).fill(palette.border)).child(
        row()
            .h(list_h.max(30.0))
            .px(12.0)
            .center_y()
            .child(text("已关闭的笔记本").font(UI).color(palette.on_background)),
    )
}

/// 页签留在顶上的灰色带里。白色正文和两侧面板从同一高度开始。
fn center(app: &App, palette: &Palette) -> El {
    let body = if app.open_doc.is_some() {
        doc_body(app, palette).key("editor")
    } else {
        empty_editor(palette)
    };
    col().h_full().child(tab_bar(app, palette)).child(
        body.grow(1.0)
            .min_h(0.0)
            .radius(PANEL_RADIUS)
            .clip_rounded(PANEL_RADIUS)
            .fill(palette.background),
    )
}

fn tab_bar(app: &App, palette: &Palette) -> El {
    let left_pad = (LEFT_TOOLS - left_cover(app)).max(0.0);
    let right_pad = (RIGHT_CLUSTER - right_cover(app)).max(0.0);
    let mut bar = row()
        .key("editor-tab")
        .h(TOP_BAND)
        .w_full()
        .pl(left_pad)
        .pr(right_pad)
        .center_y()
        .window_drag();
    if let Some(doc) = app.open_doc.and_then(|id| app.doc(id)) {
        bar = bar.child(
            row()
                .h(29.0)
                .ml(4.0)
                .px(8.0)
                .max_w(186.0)
                .radius(6.0)
                .center_y()
                .fill(palette.primary_lightest)
                .child(
                    text(doc.title.clone())
                        .font(TAB)
                        .color(palette.on_background)
                        .truncate(),
                ),
        );
    }
    bar.child(el().grow(1.0).h_full().window_drag())
}

fn left_cover(app: &App) -> f32 {
    let mut width = column_width(app.show_rails, app.left_dock);
    if app.left_dock.is_some() {
        width += GAP;
    }
    width
}

fn right_cover(app: &App) -> f32 {
    let mut width = if app.show_rails { DOCK_W } else { 0.0 };
    if let Some(id) = app.right_dock {
        width += id.width() + GAP;
    }
    width
}

fn empty_editor(palette: &Palette) -> El {
    col().key("empty").w_full().h_full().center().child(
        row()
            .h(32.0)
            .px(8.0)
            .center_y()
            .gap(8.0)
            .focusable(true)
            .on_press(|state: &mut App| state.new_doc())
            .child(glyph(&icons::FILE, 18.0, palette.on_surface))
            .child(text("新建文档").font(EMPTY_LABEL).color(palette.on_surface)),
    )
}

fn doc_body(app: &App, palette: &Palette) -> El {
    let Some(doc) = app.open_doc.and_then(|id| app.doc(id)) else {
        return col();
    };
    let notebook = app
        .notebooks
        .iter()
        .find(|item| item.id == app.selected)
        .map(|item| item.name.clone())
        .unwrap_or_default();
    let mut blocks = col()
        .key("blocks")
        .w_full()
        .pl(24.0)
        .pr(16.0)
        .pt(16.0)
        .pb(24.0)
        .gap(8.0);
    for block in &doc.blocks {
        blocks = blocks.child(
            text(block.text.clone())
                .key(format!("block-{}", block.id.0))
                .font(PROSE)
                .color(palette.on_background),
        );
    }
    blocks = blocks.child(draft(app, palette));
    col()
        .w_full()
        .h_full()
        .child(breadcrumb(&notebook, &doc.title, palette))
        .child(
            col()
                .w_full()
                .grow(1.0)
                .min_h(0.0)
                .scroll(ScrollSpec::default())
                .child(
                    text(doc.title.clone())
                        .key("doc-title")
                        .font(DOC_TITLE)
                        .color(palette.on_background)
                        .mt(34.0)
                        .ml(24.0)
                        .mr(16.0),
                )
                .child(blocks),
        )
}

fn breadcrumb(notebook: &str, title: &str, palette: &Palette) -> El {
    row()
        .h(TOP_BAND)
        .px(8.0)
        .center_y()
        .gap(4.0)
        .child(text(notebook).font(UI).color(palette.on_surface))
        .child(glyph(&icons::RIGHT, 12.0, palette.on_surface_light))
        .child(text(title).font(UI).color(palette.on_background).truncate())
}

fn draft(app: &App, palette: &Palette) -> El {
    text_input(&app.draft, PROSE)
        .key("draft")
        .w_full()
        .min_h(26.0)
        .padding(0.0)
        .fill(Color::TRANSPARENT)
        .color(palette.on_background)
        .placeholder("", palette.on_surface_light)
        .single_line()
        .label_static("正文")
        .on_edit(|state: &mut App| &mut state.draft)
        .on_submit(|state: &mut App, _: &mut Tx| state.commit_draft())
}

fn status(palette: &Palette) -> El {
    row()
        .key("status")
        .h(STATUS_H)
        .w_full()
        .px(7.0)
        .center_y()
        .child(
            row()
                .key("bar-dock")
                .w(28.0)
                .h(28.0)
                .center()
                .focusable(true)
                .label_static("显示/隐藏停靠栏")
                .on_press(|state: &mut App| state.toggle_rails())
                .child(glyph(&icons::HIDE_DOCK, 15.5, palette.on_surface_light)),
        )
        .child(el().grow(1.0))
        .child(
            row()
                .key("status-help")
                .w(28.0)
                .h(28.0)
                .center()
                .child(glyph(&icons::HELP, 15.5, palette.on_surface_light)),
        )
}

fn left_tools(palette: &Palette) -> El {
    row()
        .key("top-left")
        .w(LEFT_TOOLS)
        .h(TOP_BAND)
        .pl(5.0)
        .center_y()
        .child(workspace(palette))
        .child(tool(
            "bar-sync",
            "同步",
            &icons::CLOUD,
            palette,
            false,
            |_| {},
        ))
        .child(tool(
            "bar-daily",
            "日记",
            &icons::CALENDAR,
            palette,
            false,
            |_| {},
        ))
        .child(tool(
            "bar-cards",
            "闪卡",
            &icons::CARDS,
            palette,
            false,
            |_| {},
        ))
        .child(tool(
            "bar-back",
            "后退",
            &icons::BACK,
            palette,
            false,
            |_| {},
        ))
        .child(tool(
            "bar-forward",
            "前进",
            &icons::FORWARD,
            palette,
            false,
            |_| {},
        ))
}

fn right_tools(palette: &Palette) -> El {
    row()
        .key("top-right")
        .w(RIGHT_CLUSTER)
        .h(TOP_BAND)
        .center_y()
        .child(tool(
            "bar-plugin",
            "插件",
            &icons::PLUGIN,
            palette,
            true,
            |_| {},
        ))
        .child(tool(
            "bar-command",
            "命令面板",
            &icons::TERMINAL,
            palette,
            true,
            |_| {},
        ))
        .child(tool(
            "bar-search",
            "搜索",
            &icons::SEARCH,
            palette,
            true,
            |_| {},
        ))
        .child(tool(
            "bar-mode",
            "外观",
            &icons::LIGHT,
            palette,
            true,
            |_| {},
        ))
        .child(tool(
            "bar-more",
            "更多",
            &icons::MORE,
            palette,
            true,
            |_| {},
        ))
        .child(caption(palette))
}

fn workspace(palette: &Palette) -> El {
    row()
        .w(WORKSPACE_W)
        .h(32.0)
        .px(4.0)
        .center_y()
        .gap(4.0)
        .child(
            text("思源")
                .font(UI_SMALL)
                .color(palette.on_surface_light)
                .truncate(),
        )
        .child(glyph(&icons::DOWN, 12.0, palette.on_surface_light))
}

fn tool(
    key: &str,
    name: &'static str,
    glyph_icon: &'static Icon,
    palette: &Palette,
    enabled: bool,
    on_press: impl Fn(&mut App) + 'static,
) -> El {
    let mut button = row()
        .key(key)
        .label_static(name)
        .w(TOOL_SLOT)
        .h(32.0)
        .center()
        .radius(6.0)
        .focusable(enabled)
        .child(glyph(glyph_icon, 15.5, palette.on_surface_light));
    if enabled {
        button = button.on_press(on_press);
    } else {
        button = button.opacity(0.54);
    }
    button
}

fn caption(palette: &Palette) -> El {
    row()
        .w(CAPTION_W)
        .h(TOP_BAND)
        .child(caption_button(
            "win-min",
            "最小化",
            &icons::MIN,
            41.5,
            palette,
            |_, tx| tx.minimize(),
        ))
        .child(caption_button(
            "win-max",
            "最大化",
            &icons::MAX,
            41.5,
            palette,
            |_, tx| tx.toggle_maximized(),
        ))
        .child(caption_button(
            "win-close",
            "关闭",
            &icons::CLOSE,
            45.5,
            palette,
            |_, tx| tx.close_window(),
        ))
}

fn caption_button(
    key: &str,
    name: &'static str,
    glyph_icon: &'static Icon,
    width: f32,
    palette: &Palette,
    on_press: impl Fn(&mut App, &mut Tx) + 'static,
) -> El {
    row()
        .key(key)
        .label_static(name)
        .w(width)
        .h(TOP_BAND)
        .center()
        .focusable(true)
        .on_press_tx(on_press)
        .child(glyph(glyph_icon, 12.0, palette.on_surface))
}

fn phone(app: &App, palette: &Palette, safe_bottom: f32) -> El {
    let offset = safe_bottom.max(24.0) + 8.0;
    let width = app.width().max(MOBILE_BAR);
    let bar_w = (width - 32.0).min(MOBILE_BAR * 6.0);
    let body = if app.pane == Pane::Document {
        doc_body(app, palette).key("editor").grow(1.0).min_h(0.0)
    } else {
        phone_library(app, palette).grow(1.0).min_h(0.0)
    };
    col()
        .w_full()
        .h_full()
        .fill(palette.background)
        .child(if app.pane == Pane::Document {
            phone_doc_bar(app, palette)
        } else {
            phone_side_bar(app, palette)
        })
        .child(body)
        .child(
            row()
                .h(MOBILE_BAR)
                .w_full()
                .center()
                .child(phone_bottom(app, palette, bar_w)),
        )
        .child(el().h(offset))
}

fn phone_doc_bar(app: &App, palette: &Palette) -> El {
    let title = app
        .open_doc
        .and_then(|id| app.doc(id))
        .map(|doc| doc.title.clone())
        .unwrap_or_default();
    row()
        .key("mobile-top")
        .h(MOBILE_BAR)
        .w_full()
        .px(4.0)
        .center_y()
        .child(phone_icon(
            "panel-left",
            "文档",
            &icons::PANEL_LEFT,
            palette,
            true,
            |state| state.back(),
        ))
        .child(
            text(title)
                .font(PROSE)
                .color(palette.on_background)
                .truncate()
                .grow(1.0)
                .min_w(0.0)
                .ml(8.0),
        )
        .child(glyph(&icons::CLOUD, 18.0, palette.on_surface))
        .child(phone_icon(
            "panel-right",
            "侧栏",
            &icons::PANEL_RIGHT,
            palette,
            true,
            |_| {},
        ))
}

fn phone_side_bar(app: &App, palette: &Palette) -> El {
    row()
        .key("mobile-top")
        .h(MOBILE_BAR)
        .w_full()
        .px(4.0)
        .center_y()
        .child(side_tab(app, palette, DockId::File, &icons::FILES))
        .child(side_tab(app, palette, DockId::Bookmark, &icons::BOOKMARK))
        .child(side_tab(app, palette, DockId::Tag, &icons::TAG))
        .child(side_tab(app, palette, DockId::Inbox, &icons::INBOX))
        .child(el().grow(1.0))
}

fn side_tab(app: &App, palette: &Palette, id: DockId, glyph_icon: &'static Icon) -> El {
    let active = app.side_tab == id;
    let mut button = row()
        .key(format!("side-{}", id.key()))
        .w(40.0)
        .h(40.0)
        .mx(4.0)
        .my(4.0)
        .radius(6.0)
        .center()
        .focusable(true)
        .label(id.label())
        .on_press(move |state: &mut App| state.show_side(id));
    if active {
        button = button.fill(palette.list_hover);
    }
    button.child(glyph(glyph_icon, 20.0, palette.on_surface))
}

fn phone_library(app: &App, palette: &Palette) -> El {
    let mut column = col().key("library").w_full().h_full();
    if app.side_tab == DockId::File {
        column = column.child(file_tree(app, palette, MOBILE_LIST_H, true));
    } else {
        column = column.child(
            col().padding(16.0).child(
                text(app.side_tab.label())
                    .font(PROSE)
                    .color(palette.on_surface),
            ),
        );
    }
    column
}

fn phone_bottom(app: &App, palette: &Palette, width: f32) -> El {
    let back_enabled = app.pane == Pane::Document;
    let count = if app.open_doc.is_some() { "1" } else { "0" };
    row()
        .key("bottom-bar")
        .w(width)
        .h(MOBILE_BAR)
        .radius(MOBILE_BAR / 2.0)
        .border(0.5, palette.border)
        .fill(palette.background)
        .shadow(2.0, 8.0, theme::rgba(0, 0, 0, 0.16))
        .child(phone_slot(
            "back",
            "后退",
            glyph(&icons::LEFT, 20.0, palette.on_background),
            !back_enabled,
            |state| state.back(),
        ))
        .child(phone_slot(
            "forward",
            "前进",
            glyph(&icons::RIGHT, 20.0, palette.on_background),
            true,
            |_| {},
        ))
        .child(phone_slot(
            "documents",
            "文档",
            glyph(&icons::FILES, 20.0, palette.on_background),
            false,
            |state| state.back(),
        ))
        .child(phone_slot(
            "tabs",
            "页签",
            text(count).font(UI).color(palette.on_background),
            false,
            |_| {},
        ))
        .child(phone_slot(
            "search",
            "搜索",
            glyph(&icons::SEARCH, 20.0, palette.on_background),
            false,
            |_| {},
        ))
        .child(phone_slot(
            "more",
            "更多",
            glyph(&icons::MORE, 20.0, palette.on_background),
            false,
            |_| {},
        ))
}

fn phone_slot(
    key: &str,
    name: &'static str,
    child: El,
    disabled: bool,
    on_press: impl Fn(&mut App) + 'static,
) -> El {
    let mut slot = row()
        .key(key)
        .label_static(name)
        .grow(1.0)
        .h(MOBILE_BAR)
        .center()
        .focusable(!disabled)
        .child(child);
    if disabled {
        slot = slot.opacity(0.38);
    } else {
        slot = slot.on_press(on_press);
    }
    slot
}

fn phone_icon(
    key: &str,
    name: &'static str,
    glyph_icon: &'static Icon,
    palette: &Palette,
    enabled: bool,
    on_press: impl Fn(&mut App) + 'static,
) -> El {
    let mut button = row()
        .key(key)
        .label_static(name)
        .w(MOBILE_BAR)
        .h(MOBILE_BAR)
        .center()
        .focusable(enabled)
        .child(glyph(glyph_icon, 20.0, palette.on_surface));
    if enabled {
        button = button.on_press(on_press);
    }
    button
}

fn glyph(glyph_icon: &'static Icon, size: f32, color: Color) -> El {
    icon(glyph_icon, size).color(color)
}

fn dock_icon(id: DockId) -> &'static Icon {
    match id {
        DockId::File => &icons::FILES,
        DockId::Outline => &icons::OUTLINE,
        DockId::Inbox => &icons::INBOX,
        DockId::Bookmark => &icons::BOOKMARK,
        DockId::Tag => &icons::TAG,
        DockId::Agent => &icons::SPARKLES,
        DockId::Graph => &icons::GRAPH,
        DockId::GlobalGraph => &icons::GLOBAL_GRAPH,
        DockId::Backlink => &icons::LINK,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::DocId;
    use crate::theme::{FILE_W, GAP, MOBILE_BAR, STATUS_H, TOP_BAND};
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

    fn box_of(runtime: &Runtime<App>, key: &str) -> [f32; 4] {
        runtime
            .presented(key)
            .unwrap_or_else(|| panic!("missing {key}"))
            .0
    }

    fn near(actual: f32, expected: f32) -> bool {
        (actual - expected).abs() < 1.0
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
    fn desktop_chrome_uses_the_official_metrics() {
        let runtime = runtime((1100.0, 720.0));
        let library = box_of(&runtime, "library");
        let dock = box_of(&runtime, "dock-left");
        let tab = box_of(&runtime, "editor-tab");
        let status = box_of(&runtime, "status");
        let close = box_of(&runtime, "win-close");
        assert!(near(library[2], FILE_W), "file tree {}", library[2]);
        assert!(near(library[0], DOCK_W), "file tree x {}", library[0]);
        assert!(near(library[1], TOP_BAND), "file tree y {}", library[1]);
        assert!(near(dock[2], DOCK_W));
        assert!(near(dock[1], TOP_BAND));
        let editor = box_of(&runtime, "empty");
        assert!(near(tab[0], DOCK_W + FILE_W + GAP), "tab x {}", tab[0]);
        assert!(near(tab[1], 0.0));
        assert!(near(tab[3], TOP_BAND));
        assert!(near(editor[1], TOP_BAND), "editor card y {}", editor[1]);
        assert!(
            near(editor[1], library[1]),
            "editor {} library {}",
            editor[1],
            library[1]
        );
        assert!(
            near(editor[1] + editor[3], library[1] + library[3]),
            "editor bottom {} library bottom {}",
            editor[1] + editor[3],
            library[1] + library[3]
        );
        assert!(near(status[3], STATUS_H));
        assert!(near(status[1] + status[3], 720.0));
        assert!(
            near(close[0] + close[2], 1100.0),
            "close edge {}",
            close[0] + close[2]
        );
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
    fn phone_bars_use_the_official_height() {
        let runtime = runtime((360.0, 800.0));
        let top = box_of(&runtime, "mobile-top");
        let bar = box_of(&runtime, "bottom-bar");
        let doc = box_of(&runtime, "doc-1");
        assert!(near(top[3], MOBILE_BAR));
        assert!(near(bar[3], MOBILE_BAR));
        assert!(near(bar[2], MOBILE_BAR * 6.0), "bar width {}", bar[2]);
        assert!(doc[3] >= MOBILE_LIST_H);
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
        let library = box_of(&runtime, "library");
        let editor = box_of(&runtime, "editor");
        assert!(near(editor[1], library[1]), "open editor {}", editor[1]);
    }

    #[test]
    fn enter_in_the_paragraph_appends_the_draft() {
        let mut runtime = runtime((1100.0, 720.0));
        tap(&mut runtime, "doc-1");
        runtime.state.draft.replace_text("第二段");
        runtime.frame(0.0);
        tap(&mut runtime, "draft");
        runtime.key(KeyEvent {
            key: Key::Enter,
            mods: rune::Mods::default(),
        });
        runtime.frame(1.0 / 60.0);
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
