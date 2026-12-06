use egui::{Color32, Context, Visuals};

/// User-selectable color theme.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ThemeMode {
    Dark,
    Light,
}

impl ThemeMode {
    pub fn toggle(&mut self) {
        *self = match self {
            Self::Dark => Self::Light,
            Self::Light => Self::Dark,
        };
    }

    pub const fn palette(self) -> ThemePalette {
        match self {
            Self::Dark => ThemePalette::dark(),
            Self::Light => ThemePalette::light(),
        }
    }
}

/// Cohesive minimalist palette for Dark and Light modes.
#[derive(Clone, Copy, Debug)]
pub struct ThemePalette {
    pub is_dark: bool,
    pub bg: Color32,
    pub surface: Color32,
    pub surface_elevated: Color32,
    pub border: Color32,
    pub cell_hidden: Color32,
    pub cell_hidden_highlight: Color32,
    pub cell_hidden_pressed: Color32,
    pub cell_revealed: Color32,
    pub cell_revealed_border: Color32,
    pub cell_mine_exploded: Color32,
    pub cell_wrong_flag: Color32,
    pub text_primary: Color32,
    pub text_muted: Color32,
    pub dig_accent: Color32,
    pub flag_accent: Color32,
    pub win_accent: Color32,
    pub loss_accent: Color32,
    pub mine_body: Color32,
    pub number_colors: [Color32; 8],
}

impl ThemePalette {
    pub const fn dark() -> Self {
        Self {
            is_dark: true,
            bg: Color32::from_rgb(15, 23, 42),                 // #0F172A
            surface: Color32::from_rgb(24, 34, 56),            // #182238
            surface_elevated: Color32::from_rgb(36, 49, 76),   // #24314C
            border: Color32::from_rgb(51, 65, 85),             // #334155
            cell_hidden: Color32::from_rgb(51, 65, 85),        // #334155
            cell_hidden_highlight: Color32::from_rgb(71, 85, 105),
            cell_hidden_pressed: Color32::from_rgb(38, 50, 68),
            cell_revealed: Color32::from_rgb(20, 29, 48),      // #141D30
            cell_revealed_border: Color32::from_rgb(35, 48, 74),
            cell_mine_exploded: Color32::from_rgb(185, 28, 28),
            cell_wrong_flag: Color32::from_rgb(88, 28, 42),
            text_primary: Color32::from_rgb(241, 245, 249),    // #F1F5F9
            text_muted: Color32::from_rgb(148, 163, 184),      // #94A3B8
            dig_accent: Color32::from_rgb(59, 130, 246),       // #3B82F6
            flag_accent: Color32::from_rgb(244, 63, 94),       // #F43F5E
            win_accent: Color32::from_rgb(16, 185, 129),       // #10B981
            loss_accent: Color32::from_rgb(239, 68, 68),       // #EF4444
            mine_body: Color32::from_rgb(226, 232, 240),
            number_colors: [
                Color32::from_rgb(96, 165, 250),  // 1: Blue
                Color32::from_rgb(52, 211, 153),  // 2: Emerald
                Color32::from_rgb(248, 113, 113), // 3: Coral Red
                Color32::from_rgb(167, 139, 250), // 4: Violet
                Color32::from_rgb(251, 191, 36),  // 5: Amber
                Color32::from_rgb(45, 212, 191),  // 6: Teal
                Color32::from_rgb(226, 232, 240), // 7: Light Slate
                Color32::from_rgb(148, 163, 184), // 8: Muted Slate
            ],
        }
    }

    pub const fn light() -> Self {
        Self {
            is_dark: false,
            bg: Color32::from_rgb(241, 245, 249),              // #F1F5F9
            surface: Color32::from_rgb(255, 255, 255),         // #FFFFFF
            surface_elevated: Color32::from_rgb(226, 232, 240),
            border: Color32::from_rgb(203, 213, 225),          // #CBD5E1
            cell_hidden: Color32::from_rgb(226, 232, 240),     // #E2E8F0
            cell_hidden_highlight: Color32::from_rgb(203, 213, 225),
            cell_hidden_pressed: Color32::from_rgb(190, 202, 218),
            cell_revealed: Color32::from_rgb(248, 250, 252),   // #F8FAFC
            cell_revealed_border: Color32::from_rgb(218, 226, 236),
            cell_mine_exploded: Color32::from_rgb(254, 202, 202),
            cell_wrong_flag: Color32::from_rgb(254, 226, 226),
            text_primary: Color32::from_rgb(15, 23, 42),       // #0F172A
            text_muted: Color32::from_rgb(100, 116, 139),      // #64748B
            dig_accent: Color32::from_rgb(37, 99, 235),        // #2563EB
            flag_accent: Color32::from_rgb(225, 29, 72),       // #E11D48
            win_accent: Color32::from_rgb(5, 150, 105),        // #059669
            loss_accent: Color32::from_rgb(220, 38, 38),       // #DC2626
            mine_body: Color32::from_rgb(30, 41, 59),
            number_colors: [
                Color32::from_rgb(37, 99, 235),   // 1: Blue
                Color32::from_rgb(5, 150, 105),   // 2: Emerald
                Color32::from_rgb(220, 38, 38),   // 3: Red
                Color32::from_rgb(124, 58, 237),  // 4: Purple
                Color32::from_rgb(180, 83, 9),    // 5: Amber-Brown
                Color32::from_rgb(13, 148, 136),  // 6: Teal
                Color32::from_rgb(30, 41, 59),    // 7: Charcoal
                Color32::from_rgb(100, 116, 139), // 8: Slate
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
        visuals.panel_fill = self.bg;
        visuals.window_fill = self.surface;
        visuals.extreme_bg_color = self.surface;
        visuals.faint_bg_color = self.surface_elevated;
        visuals.widgets.noninteractive.bg_fill = self.surface;
        visuals.widgets.noninteractive.fg_stroke.color = self.text_primary;
        visuals.widgets.inactive.bg_fill = self.surface_elevated;
        visuals.widgets.inactive.fg_stroke.color = self.text_primary;
        visuals.widgets.hovered.bg_fill = self.surface_elevated;
        visuals.widgets.hovered.fg_stroke.color = self.text_primary;
        visuals.widgets.active.bg_fill = self.dig_accent;
        visuals.widgets.active.fg_stroke.color = Color32::WHITE;
        ctx.set_visuals(visuals);
    }
}
