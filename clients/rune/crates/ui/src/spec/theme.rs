use rune::Color;
use rune::tok::TextStyle;

/// 官方默认密度。这些数是样式里的回退值。
pub const SPLIT_MIN_WIDTH: f32 = 720.0;
/// `--b3-ui-panel-height`。顶栏收起后，页签带和两侧停靠栏的上沿都用这个高度。
pub const TOP_BAND: f32 = 42.0;
/// `--b3-ui-dock-width`。
pub const DOCK_W: f32 = 42.0;
/// 官方 dock 项高度。
pub const DOCK_ITEM_HEIGHT: f32 = 40.0;
/// 官方 dock 图标尺寸。
pub const DOCK_ICON_SIZE: f32 = 26.0;
/// `--b3-layout-space`。
pub const GAP: f32 = 4.0;
/// `--b3-ui-status-height`。
pub const STATUS_H: f32 = 32.0;
/// `--b3-border-radius-b`。
pub const PANEL_RADIUS: f32 = 12.0;
/// `--b3-ui-list-height`。
pub const LIST_H: f32 = 28.0;
/// 手机文档列表的行高。
pub const MOBILE_LIST_H: f32 = 40.0;
/// `--mobile-topbar-height` 和 `--mobile-bottom-bar-height`。
pub const MOBILE_BAR: f32 = 48.0;
/// 空布局里文档树的宽度。收集箱、关系图和反向链接是 320。
pub const FILE_W: f32 = 232.0;
pub const SIDE_W: f32 = 320.0;
/// 窗口按钮宽度：两侧 13 点内边距加 15.5 点图标，关闭按钮两侧 15 点。三者相加是 128.5。
pub const CAPTION_W: f32 = 41.5 + 41.5 + 45.5;
pub const TOOL_SLOT: f32 = 28.0;
pub const RIGHT_TOOLS: f32 = TOOL_SLOT * 5.0;
pub const RIGHT_CLUSTER: f32 = RIGHT_TOOLS + CAPTION_W;
pub const WORKSPACE_W: f32 = 72.0;
pub const LEFT_TOOLS: f32 = 5.0 + WORKSPACE_W + RIGHT_TOOLS;

pub const UI: TextStyle = TextStyle::new(14.0, 400.0).lh(20.0);
pub const UI_SMALL: TextStyle = TextStyle::new(12.0, 400.0).lh(16.0);
pub const TAB: TextStyle = TextStyle::new(13.0, 400.0).lh(22.0);
pub const PROSE: TextStyle = TextStyle::new(16.0, 400.0).lh(26.0);
pub const DOC_TITLE: TextStyle = TextStyle::new(32.0, 700.0).lh(52.0);
pub const EMPTY_LABEL: TextStyle = TextStyle::new(17.0, 400.0).lh(24.0);

#[derive(Clone, Copy)]
pub struct Palette {
    pub body: Color,
    pub background: Color,
    pub on_background: Color,
    pub on_surface: Color,
    pub on_surface_light: Color,
    pub on_surface_lighter: Color,
    pub primary: Color,
    pub primary_lightest: Color,
    pub on_primary: Color,
    pub border: Color,
    pub list_hover: Color,
}

impl Palette {
    pub fn from_dark(dark: bool) -> Self {
        if dark {
            Self::midnight()
        } else {
            Self::daylight()
        }
    }

    /// `appearance/themes/daylight/theme.css`。
    pub fn daylight() -> Self {
        Self {
            body: rgb(0xEB, 0xEC, 0xF0),
            background: rgb(0xFF, 0xFF, 0xFF),
            on_background: rgb(0x22, 0x22, 0x22),
            on_surface: rgb(0x5F, 0x63, 0x68),
            on_surface_light: rgba(95, 99, 104, 0.68),
            on_surface_lighter: rgb(0xC8, 0xCC, 0xD6),
            primary: rgb(0x35, 0x75, 0xF0),
            primary_lightest: rgba(53, 117, 240, 0.12),
            on_primary: rgb(0xFF, 0xFF, 0xFF),
            border: rgb(0xE0, 0xE0, 0xE0),
            list_hover: rgba(0, 0, 0, 0.075),
        }
    }

    /// `appearance/themes/midnight/theme.css`。
    pub fn midnight() -> Self {
        Self {
            body: rgb(0x2E, 0x32, 0x36),
            background: rgb(0x1E, 0x1E, 0x1E),
            on_background: rgb(0xDA, 0xDA, 0xDA),
            on_surface: rgb(0x9A, 0xA0, 0xA6),
            on_surface_light: rgb(0xBA, 0xBA, 0xBA),
            on_surface_lighter: rgb(0x54, 0x54, 0x54),
            primary: rgb(0x35, 0x75, 0xF0),
            primary_lightest: rgba(53, 117, 240, 0.24),
            on_primary: rgb(0xFF, 0xFF, 0xFF),
            border: rgba(230, 230, 230, 0.1),
            list_hover: rgba(255, 255, 255, 0.08),
        }
    }
}

fn channel(byte: u8) -> f32 {
    let c = byte as f32 / 255.0;
    if c <= 0.04045 {
        c / 12.92
    } else {
        ((c + 0.055) / 1.055).powf(2.4)
    }
}

pub fn rgb(r: u8, g: u8, b: u8) -> Color {
    Color {
        r: channel(r),
        g: channel(g),
        b: channel(b),
        a: 1.0,
    }
}

pub fn rgba(r: u8, g: u8, b: u8, a: f32) -> Color {
    rgb(r, g, b).alpha(a)
}

#[cfg(test)]
mod tests {
    use super::{DOCK_ICON_SIZE, DOCK_ITEM_HEIGHT};

    #[test]
    fn dock_geometry_matches_the_official_metrics() {
        assert_eq!(DOCK_ITEM_HEIGHT, 40.0);
        assert_eq!(DOCK_ICON_SIZE, 26.0);
    }
}
