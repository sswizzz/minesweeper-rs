use egui::{Color32, Context, Visuals};

/// User-selectable color theme matching classic Light, Dark & OLED Minesweeper styles.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ThemeMode {
    Dark,
    Oled,
    Light,
}

impl ThemeMode {
    pub fn toggle(&mut self) {
        *self = match self {
            Self::Dark => Self::Oled,
            Self::Oled => Self::Light,
            Self::Light => Self::Dark,
        };
    }

    pub const fn palette(self) -> ThemePalette {
        match self {
            Self::Dark => ThemePalette::dark(),
            Self::Oled => ThemePalette::oled(),
            Self::Light => ThemePalette::light(),
        }
    }
}

/// Classic 3D-bevel color tokens for Light (Classic Win95), Dark (Charcoal) & OLED themes.
#[derive(Clone, Copy, Debug)]
pub struct ThemePalette {
    pub is_dark: bool,
    pub chassis_bg: Color32,
    pub surface: Color32,
    pub bevel_light: Color32,
    pub bevel_dark: Color32,
    pub cell_hidden: Color32,
    pub cell_revealed: Color32,
    pub cell_grid_line: Color32,
    pub cell_mine_exploded: Color32,
    pub cell_wrong_flag: Color32,
    pub cell_correct_flag: Color32,
    pub led_bg: Color32,
    pub led_off: Color32,
    pub led_on: Color32,
    pub smiley_fill: Color32,
    pub smiley_outline: Color32,
    pub mine_body: Color32,
    pub flag_pole: Color32,
    pub flag_accent: Color32,
    pub text_primary: Color32,
    pub text_muted: Color32,
    pub dig_accent: Color32,
    pub win_accent: Color32,
    pub loss_accent: Color32,
    pub number_colors: [Color32; 8],
}

impl ThemePalette {
    pub const fn dark() -> Self {
        Self {
            is_dark: true,
            chassis_bg: Color32::from_rgb(56, 64, 72),
            surface: Color32::from_rgb(56, 64, 72),
            bevel_light: Color32::from_rgb(94, 104, 114),
            bevel_dark: Color32::from_rgb(28, 33, 38),
            cell_hidden: Color32::from_rgb(70, 79, 88),
            cell_revealed: Color32::from_rgb(49, 56, 64),
            cell_grid_line: Color32::from_rgb(33, 38, 44),
            cell_mine_exploded: Color32::from_rgb(185, 28, 28),
            cell_wrong_flag: Color32::from_rgb(96, 36, 44),
            cell_correct_flag: Color32::from_rgb(45, 88, 66),
            led_bg: Color32::from_rgb(22, 24, 26),
            led_off: Color32::from_rgb(66, 18, 18),
            led_on: Color32::from_rgb(220, 38, 38),
            smiley_fill: Color32::from_rgb(224, 174, 72),
            smiley_outline: Color32::from_rgb(20, 22, 24),
            mine_body: Color32::from_rgb(220, 227, 234),
            flag_pole: Color32::from_rgb(226, 232, 240),
            flag_accent: Color32::from_rgb(240, 68, 82),
            text_primary: Color32::from_rgb(229, 233, 240),
            text_muted: Color32::from_rgb(156, 163, 175),
            dig_accent: Color32::from_rgb(124, 180, 240),
            win_accent: Color32::from_rgb(120, 202, 120),
            loss_accent: Color32::from_rgb(235, 123, 133),
            number_colors: [
                Color32::from_rgb(124, 180, 240), // 1: Soft Sky Blue
                Color32::from_rgb(120, 202, 120), // 2: Soft Mint Green
                Color32::from_rgb(235, 123, 133), // 3: Coral Pink-Red
                Color32::from_rgb(176, 149, 248), // 4: Soft Lavender
                Color32::from_rgb(242, 166, 90),  // 5: Warm Amber
                Color32::from_rgb(92, 214, 198),  // 6: Soft Teal
                Color32::from_rgb(229, 233, 240), // 7: Light Slate
                Color32::from_rgb(156, 163, 175), // 8: Muted Gray
            ],
        }
    }

    pub const fn oled() -> Self {
        Self {
            is_dark: true,
            chassis_bg: Color32::BLACK,
            surface: Color32::from_rgb(13, 15, 18),
            bevel_light: Color32::from_rgb(53, 59, 69),
            bevel_dark: Color32::from_rgb(7, 8, 10),
            cell_hidden: Color32::from_rgb(22, 25, 30),
            cell_revealed: Color32::BLACK,
            cell_grid_line: Color32::from_rgb(24, 26, 31),
            cell_mine_exploded: Color32::from_rgb(185, 28, 28),
            cell_wrong_flag: Color32::from_rgb(74, 20, 28),
            cell_correct_flag: Color32::from_rgb(21, 61, 41),
            led_bg: Color32::BLACK,
            led_off: Color32::from_rgb(43, 6, 6),
            led_on: Color32::from_rgb(255, 42, 42),
            smiley_fill: Color32::from_rgb(232, 184, 75),
            smiley_outline: Color32::BLACK,
            mine_body: Color32::from_rgb(226, 232, 240),
            flag_pole: Color32::from_rgb(229, 233, 240),
            flag_accent: Color32::from_rgb(255, 59, 78),
            text_primary: Color32::from_rgb(241, 245, 249),
            text_muted: Color32::from_rgb(148, 163, 184),
            dig_accent: Color32::from_rgb(88, 180, 255),
            win_accent: Color32::from_rgb(82, 224, 136),
            loss_accent: Color32::from_rgb(255, 94, 108),
            number_colors: [
                Color32::from_rgb(88, 180, 255),  // 1: Electric Sky Blue
                Color32::from_rgb(82, 224, 136),  // 2: Crisp Emerald
                Color32::from_rgb(255, 94, 108),  // 3: Vivid Coral Red
                Color32::from_rgb(180, 140, 255), // 4: Bright Violet
                Color32::from_rgb(255, 180, 67),  // 5: Warm Gold Amber
                Color32::from_rgb(60, 232, 216),  // 6: Crisp Cyan
                Color32::from_rgb(241, 245, 249), // 7: Pure Crisp White
                Color32::from_rgb(148, 163, 184), // 8: Cool Silver
            ],
        }
    }

    pub const fn light() -> Self {
        Self {
            is_dark: false,
            chassis_bg: Color32::from_rgb(192, 192, 192),       // #c0c0c0
            surface: Color32::from_rgb(192, 192, 192),          // #c0c0c0
            bevel_light: Color32::from_rgb(254, 254, 254),      // #fefefe
            bevel_dark: Color32::from_rgb(129, 129, 129),       // #818181
            cell_hidden: Color32::from_rgb(192, 192, 192),      // #c0c0c0
            cell_revealed: Color32::from_rgb(192, 192, 192),    // #c0c0c0
            cell_grid_line: Color32::from_rgb(129, 129, 129),   // #818181
            cell_mine_exploded: Color32::from_rgb(255, 0, 0),   // #ff0000
            cell_wrong_flag: Color32::from_rgb(235, 165, 165),
            cell_correct_flag: Color32::from_rgb(158, 208, 168),
            led_bg: Color32::from_rgb(0, 0, 0),
            led_off: Color32::from_rgb(74, 0, 0),
            led_on: Color32::from_rgb(255, 0, 0),
            smiley_fill: Color32::from_rgb(255, 234, 0),
            smiley_outline: Color32::from_rgb(0, 0, 0),
            mine_body: Color32::from_rgb(0, 0, 0),
            flag_pole: Color32::from_rgb(0, 0, 0),
            flag_accent: Color32::from_rgb(235, 20, 20),
            text_primary: Color32::from_rgb(20, 24, 31),
            text_muted: Color32::from_rgb(76, 84, 96),
            dig_accent: Color32::from_rgb(0, 0, 205),
            win_accent: Color32::from_rgb(0, 128, 0),           // #008000
            loss_accent: Color32::from_rgb(220, 20, 20),
            number_colors: [
                Color32::from_rgb(0, 0, 255),     // 1: Blue   #0000FF
                Color32::from_rgb(0, 128, 0),     // 2: Green  #008000
                Color32::from_rgb(255, 0, 0),     // 3: Red    #FF0000
                Color32::from_rgb(0, 0, 128),     // 4: Navy   #000080
                Color32::from_rgb(128, 0, 0),     // 5: Maroon #800000
                Color32::from_rgb(0, 128, 128),   // 6: Teal   #008080
                Color32::from_rgb(0, 0, 0),       // 7: Black  #000000
                Color32::from_rgb(128, 128, 128), // 8: Gray   #808080
            ],
        }
    }

    pub const fn number_color(&self, count: u8) -> Color32 {
        if count >= 1 && count <= 8 {
            self.number_colors[(count - 1) as usize]
        } else {
            self.text_primary
        }
    }

    pub fn apply_to_ctx(&self, ctx: &Context) {
        let mut visuals = if self.is_dark {
            Visuals::dark()
        } else {
            Visuals::light()
        };
        visuals.panel_fill = self.chassis_bg;
        visuals.window_fill = self.surface;
        visuals.extreme_bg_color = self.led_bg;
        visuals.faint_bg_color = self.cell_revealed;
        visuals.widgets.noninteractive.bg_fill = self.surface;
        visuals.widgets.noninteractive.fg_stroke.color = self.text_primary;
        visuals.widgets.inactive.bg_fill = self.cell_hidden;
        visuals.widgets.inactive.fg_stroke.color = self.text_primary;
        visuals.widgets.hovered.bg_fill = self.cell_hidden;
        visuals.widgets.hovered.fg_stroke.color = self.text_primary;
        visuals.widgets.active.bg_fill = self.dig_accent;
        visuals.widgets.active.fg_stroke.color = Color32::WHITE;
        ctx.set_visuals(visuals);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn theme_mode_cycles_dark_oled_light() {
        let mut mode = ThemeMode::Dark;
        mode.toggle();
        assert_eq!(mode, ThemeMode::Oled);
        mode.toggle();
        assert_eq!(mode, ThemeMode::Light);
        mode.toggle();
        assert_eq!(mode, ThemeMode::Dark);
    }

    #[test]
    fn oled_palette_uses_true_black_surfaces() {
        let oled = ThemeMode::Oled.palette();
        assert!(oled.is_dark);
        assert_eq!(oled.chassis_bg, Color32::BLACK);
        assert_eq!(oled.cell_revealed, Color32::BLACK);
        assert_eq!(oled.led_bg, Color32::BLACK);
    }

    #[test]
    fn light_palette_matches_classic_win95_spec() {
        let light = ThemeMode::Light.palette();
        assert!(!light.is_dark);
        assert_eq!(light.chassis_bg, Color32::from_rgb(0xC0, 0xC0, 0xC0));
        assert_eq!(light.bevel_light, Color32::from_rgb(0xFE, 0xFE, 0xFE));
        assert_eq!(light.bevel_dark, Color32::from_rgb(0x81, 0x81, 0x81));
        assert_eq!(light.cell_hidden, Color32::from_rgb(0xC0, 0xC0, 0xC0));
        assert_eq!(light.cell_revealed, Color32::from_rgb(0xC0, 0xC0, 0xC0));
        assert_eq!(
            light.number_colors,
            [
                Color32::from_rgb(0x00, 0x00, 0xFF),
                Color32::from_rgb(0x00, 0x80, 0x00),
                Color32::from_rgb(0xFF, 0x00, 0x00),
                Color32::from_rgb(0x00, 0x00, 0x80),
                Color32::from_rgb(0x80, 0x00, 0x00),
                Color32::from_rgb(0x00, 0x80, 0x80),
                Color32::from_rgb(0x00, 0x00, 0x00),
                Color32::from_rgb(0x80, 0x80, 0x80),
            ]
        );
    }
}
