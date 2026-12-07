use egui::Color32;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ThemeMode {
    Light,
    Dark,
}

#[derive(Debug, Clone, Copy)]
pub struct Tokens {
    pub canvas_bg: Color32,
    pub chrome_bg: Color32,
    pub sidebar_bg: Color32,
    pub page_bg: Color32,
    pub page_border: Color32,
    pub page_shadow: Color32,
    pub text_primary: Color32,
    pub text_muted: Color32,
    pub accent: Color32,
    pub accent_soft: Color32,
    pub active_para_bg: Color32,
}

impl Tokens {
    pub fn for_mode(mode: ThemeMode) -> Self {
        match mode {
            ThemeMode::Light => Self {
                canvas_bg: Color32::from_rgb(241, 243, 246),
                chrome_bg: Color32::from_rgb(250, 251, 253),
                sidebar_bg: Color32::from_rgb(246, 247, 250),
                page_bg: Color32::WHITE,
                page_border: Color32::from_rgb(214, 219, 226),
                page_shadow: Color32::from_black_alpha(22),
                text_primary: Color32::from_rgb(24, 28, 36),
                text_muted: Color32::from_rgb(94, 103, 118),
                accent: Color32::from_rgb(43, 71, 181),
                accent_soft: Color32::from_rgb(228, 234, 252),
                active_para_bg: Color32::from_rgb(246, 248, 255),
            },
            ThemeMode::Dark => Self {
                canvas_bg: Color32::from_rgb(22, 24, 29),
                chrome_bg: Color32::from_rgb(30, 33, 40),
                sidebar_bg: Color32::from_rgb(26, 29, 35),
                page_bg: Color32::from_rgb(36, 39, 46),
                page_border: Color32::from_rgb(56, 61, 72),
                page_shadow: Color32::from_black_alpha(70),
                text_primary: Color32::from_rgb(235, 238, 244),
                text_muted: Color32::from_rgb(154, 162, 176),
                accent: Color32::from_rgb(108, 138, 245),
                accent_soft: Color32::from_rgb(45, 56, 88),
                active_para_bg: Color32::from_rgb(43, 48, 59),
            },
        }
    }
}
