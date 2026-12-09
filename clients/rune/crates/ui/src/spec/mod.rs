pub mod icons;
pub mod theme;

use rune::{AppSpec, Cx, El, col, icon, row, text};

pub fn spec() -> AppSpec<()> {
    AppSpec::new("思源-rune", (1100.0, 720.0), || (), view)
}

fn view(_: &(), cx: &mut Cx<()>) -> El {
    let palette = theme::Palette::from_dark(cx.system_dark());
    col()
        .w_full()
        .h_full()
        .fill(palette.background)
        .center()
        .child(
            row()
                .gap(theme::GAP)
                .center_y()
                .child(icon(&icons::FILES, 24.0).color(palette.primary))
                .child(
                    text("思源 Rune")
                        .font(theme::PROSE)
                        .color(palette.on_background),
                ),
        )
}
