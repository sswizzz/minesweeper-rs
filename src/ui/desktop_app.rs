use std::sync::Arc;
use std::time::{Duration, Instant};

use egui::{
    Align, Align2, Area, Color32, FontData, FontDefinitions, FontFamily, FontId, Frame, Id, Key,
    Layout, Margin, Order, Panel, Pos2, Rect, RichText, ScrollArea, Sense, Shape, Stroke,
    StrokeKind, Ui, Vec2, ViewportCommand, pos2, vec2,
};

use crate::game::{Board, CellState, Difficulty, GameStatus, RevealOutcome};
use crate::storage::AppSettings;

use super::i18n::{Language, Strings};
use super::icons::{self, SmileyMood};
use super::theme::{ThemeMode, ThemePalette};
use super::desktop_viewport::{BoardAction, BoardViewport};

/// Playable quick presets shown inside the Custom board dialog `(cols, rows, mines)`.
const CUSTOM_PRESETS: [(usize, usize, usize); 6] = [
    (12, 12, 20),
    (20, 14, 50),
    (24, 20, 99),
    (30, 20, 130),
    (36, 22, 180),
    (40, 24, 220),
];

/// Desktop (Windows, macOS, Linux) Minesweeper application implementing `eframe::App`.
pub struct MinesweeperApp {
    board: Board,
    settings: AppSettings,
    viewport: BoardViewport,
    settings_open: bool,
    custom_open: bool,
    custom_cols: usize,
    custom_rows: usize,
    custom_mines: usize,
    custom_cols_buf: String,
    custom_rows_buf: String,
    custom_mines_buf: String,
    started_at: Option<Instant>,
    finished_elapsed: Option<Duration>,
    last_win_new_record: bool,
    chord_hint: Option<((usize, usize), f64)>,
    banner_dismissed: bool,
}

impl MinesweeperApp {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        Self::install_fonts(&cc.egui_ctx);
        let settings = AppSettings::load();
        settings.theme.palette().apply_to_ctx(&cc.egui_ctx);
        Self {
            board: Board::new(Difficulty::Easy),
            settings,
            viewport: BoardViewport::default(),
            settings_open: false,
            custom_open: false,
            custom_cols: 20,
            custom_rows: 14,
            custom_mines: 45,
            custom_cols_buf: "20".to_owned(),
            custom_rows_buf: "14".to_owned(),
            custom_mines_buf: "45".to_owned(),
            started_at: None,
            finished_elapsed: None,
            last_win_new_record: false,
            chord_hint: None,
            banner_dismissed: false,
        }
    }

    /// Computes a crisp desktop window inner size tailored to `difficulty`.
    pub fn window_size_for(difficulty: Difficulty) -> [f32; 2] {
        let cell = match difficulty {
            Difficulty::Easy => 34.0,
            Difficulty::Medium => 30.0,
            Difficulty::Hard | Difficulty::Custom { .. } => 28.0,
        };
        let cols = difficulty.cols() as f32;
        let rows = difficulty.rows() as f32;
        let w = (cols * cell + 36.0).clamp(380.0, 1180.0);
        let h = (rows * cell + 132.0).clamp(430.0, 800.0);
        [w, h]
    }

    fn install_fonts(ctx: &egui::Context) {
        let mut fonts = FontDefinitions::default();
        fonts.font_data.insert(
            "be_vietnam_pro".to_owned(),
            Arc::new(FontData::from_static(include_bytes!(
                "../../assets/fonts/BeVietnamPro-SemiBold.ttf"
            ))),
        );
        fonts
            .families
            .entry(FontFamily::Proportional)
            .or_default()
            .insert(0, "be_vietnam_pro".to_owned());
        fonts
            .families
            .entry(FontFamily::Monospace)
            .or_default()
            .insert(0, "be_vietnam_pro".to_owned());
        ctx.set_fonts(fonts);
    }

    fn reset_game(&mut self, difficulty: Difficulty, ctx: Option<&egui::Context>) {
        let changed_dims = self.board.cols() != difficulty.cols()
            || self.board.rows() != difficulty.rows();
        self.board.reset(difficulty);
        self.started_at = None;
        self.finished_elapsed = None;
        self.last_win_new_record = false;
        self.chord_hint = None;
        self.banner_dismissed = false;
        self.viewport.request_fit();

        if changed_dims && let Some(ctx) = ctx {
            let size = Self::window_size_for(difficulty);
            ctx.send_viewport_cmd(ViewportCommand::InnerSize(vec2(size[0], size[1])));
        }
    }

    fn replay_game(&mut self) {
        if self.board.restart_same_board() {
            self.started_at = None;
            self.finished_elapsed = None;
            self.last_win_new_record = false;
            self.chord_hint = None;
            self.banner_dismissed = false;
        }
    }

    fn elapsed_secs(&self) -> u64 {
        if let Some(done) = self.finished_elapsed {
            done.as_secs()
        } else if let Some(start) = self.started_at {
            start.elapsed().as_secs()
        } else {
            0
        }
    }

    fn difficulty_label(s: &Strings, diff: Difficulty) -> &'static str {
        match diff {
            Difficulty::Easy => s.easy,
            Difficulty::Medium => s.medium,
            Difficulty::Hard => s.hard,
            Difficulty::Custom { .. } => s.custom,
        }
    }

    fn current_smiley_mood(&self) -> SmileyMood {
        match self.board.status() {
            GameStatus::Won => SmileyMood::Cool,
            GameStatus::Lost { .. } => SmileyMood::Dead,
            GameStatus::Ready | GameStatus::Playing => {
                if self.viewport.chord_preview_cell().is_some() {
                    return SmileyMood::Surprised;
                }
                if let Some((c, r)) = self.viewport.pressed_cell()
                    && self
                        .board
                        .cell(c, r)
                        .is_some_and(|cell| cell.state == CellState::Hidden)
                {
                    SmileyMood::Surprised
                } else {
                    SmileyMood::Happy
                }
            }
        }
    }

    fn any_modal_open(&self) -> bool {
        self.settings_open || self.custom_open
    }

    fn handle_shortcuts(&mut self, ctx: &egui::Context) {
        if ctx.input(|i| i.key_pressed(Key::Escape)) {
            if self.any_modal_open() {
                self.settings_open = false;
                self.custom_open = false;
            } else if self.board.status() == GameStatus::Won {
                self.banner_dismissed = true;
            }
            return;
        }

        if self.any_modal_open() {
            return;
        }

        let (replay, reset, d1, d2, d3, toggle_theme) = ctx.input(|i| {
            let shift_r = i.modifiers.shift && i.key_pressed(Key::R);
            (
                shift_r,
                i.key_pressed(Key::F2)
                    || (!i.modifiers.shift && i.key_pressed(Key::R))
                    || i.key_pressed(Key::Space),
                i.key_pressed(Key::Num1),
                i.key_pressed(Key::Num2),
                i.key_pressed(Key::Num3),
                i.key_pressed(Key::T),
            )
        });

        if replay {
            self.replay_game();
        } else if reset {
            self.reset_game(self.board.difficulty(), Some(ctx));
        } else if d1 {
            self.reset_game(Difficulty::Easy, Some(ctx));
        } else if d2 {
            self.reset_game(Difficulty::Medium, Some(ctx));
        } else if d3 {
            self.reset_game(Difficulty::Hard, Some(ctx));
        } else if toggle_theme {
            self.settings.theme.toggle();
            self.settings.theme.palette().apply_to_ctx(ctx);
            self.settings.save();
        }
    }

    fn handle_board_action(&mut self, action: BoardAction, now: f64) {
        if self.board.is_finished() {
            return;
        }

        let was_ready = self.board.status() == GameStatus::Ready;

        match action {
            BoardAction::RevealCell(col, row) => {
                let Some(cell) = self.board.cell(col, row).copied() else {
                    return;
                };
                if cell.state == CellState::Revealed {
                    let outcome = self.board.chord(col, row);
                    if outcome == RevealOutcome::NoOp && cell.adjacent_mines > 0 {
                        self.chord_hint = Some(((col, row), now));
                    }
                } else {
                    self.board.reveal(col, row);
                }
                self.sync_timer_after_action(was_ready);
            }
            BoardAction::ToggleFlag(col, row) => {
                self.board.toggle_flag(col, row);
            }
            BoardAction::ChordCell(col, row) => {
                let outcome = self.board.chord(col, row);
                if outcome == RevealOutcome::NoOp
                    && self
                        .board
                        .cell(col, row)
                        .is_some_and(|c| c.state == CellState::Revealed && c.adjacent_mines > 0)
                {
                    self.chord_hint = Some(((col, row), now));
                }
                self.sync_timer_after_action(was_ready);
            }
        }
    }

    fn sync_timer_after_action(&mut self, was_ready: bool) {
        match self.board.status() {
            GameStatus::Playing if was_ready => {
                self.started_at = Some(Instant::now());
                self.finished_elapsed = None;
                self.last_win_new_record = false;
            }
            GameStatus::Won => {
                let elapsed = self
                    .started_at
                    .map_or(Duration::ZERO, |start| start.elapsed());
                self.finished_elapsed = Some(elapsed);
                if !self.board.is_replayed()
                    && self
                        .settings
                        .record_win(self.board.difficulty(), elapsed.as_secs())
                {
                    self.last_win_new_record = true;
                    self.settings.save();
                }
            }
            GameStatus::Lost { .. } => {
                let elapsed = self
                    .started_at
                    .map_or(Duration::ZERO, |start| start.elapsed());
                self.finished_elapsed = Some(elapsed);
            }
            GameStatus::Ready | GameStatus::Playing => {}
        }
    }

    fn draw_bevel_button(
        &self,
        ui: &mut Ui,
        palette: &ThemePalette,
        size: Vec2,
        sunken: bool,
        fill_override: Option<Color32>,
    ) -> egui::Response {
        let (rect, resp) = ui.allocate_exact_size(size, Sense::click());
        let pressed = sunken || (!self.any_modal_open() && resp.is_pointer_button_down_on());
        let fill = fill_override.unwrap_or(palette.surface);
        icons::draw_bevel_rect(
            ui.painter(),
            rect,
            2.5,
            palette.bevel_light,
            palette.bevel_dark,
            fill,
            !pressed,
        );
        resp
    }

    fn render_top_hud(&mut self, ui: &mut Ui, palette: &ThemePalette, s: &Strings) {
        Panel::top("top_hud")
            .show_separator_line(false)
            .frame(
                Frame::NONE
                    .fill(palette.chassis_bg)
                    .inner_margin(Margin {
                        left: 8,
                        right: 8,
                        top: 8,
                        bottom: 4,
                    }),
            )
            .show(ui, |ui| {
                ui.vertical(|ui| {
                    self.render_utility_bar(ui, palette, s);
                    ui.add_space(6.0);
                    self.render_classic_status_bar(ui, palette, s);
                });
            });
    }

    fn render_utility_bar(&mut self, ui: &mut Ui, palette: &ThemePalette, s: &Strings) {
        let current = self.board.difficulty();
        let show_fit = self.viewport.zoom > 1.02;

        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 4.0;
            let icon_btn_size = 30.0;
            let right_count = if show_fit { 3.0 } else { 2.0 };
            let right_reserved = icon_btn_size * right_count + 4.0 * right_count + 6.0;
            let tab_w = ((ui.available_width() - right_reserved - 12.0) / 4.0).clamp(50.0, 96.0);

            for diff in Difficulty::PRESETS {
                let selected = diff == current;
                let fill = if selected {
                    Some(palette.cell_revealed)
                } else {
                    None
                };
                let resp = self.draw_bevel_button(ui, palette, vec2(tab_w, 28.0), selected, fill);
                ui.painter().text(
                    resp.rect.center(),
                    Align2::CENTER_CENTER,
                    Self::difficulty_label(s, diff),
                    FontId::proportional(12.0),
                    if selected {
                        palette.dig_accent
                    } else {
                        palette.text_primary
                    },
                );
                if resp.clicked() && !selected && !self.any_modal_open() {
                    self.reset_game(diff, Some(ui.ctx()));
                }
            }

            // Custom difficulty button
            let custom_selected = current.is_custom();
            let custom_fill = if custom_selected {
                Some(palette.cell_revealed)
            } else {
                None
            };
            let custom_resp = self.draw_bevel_button(
                ui,
                palette,
                vec2(tab_w, 28.0),
                custom_selected || self.custom_open,
                custom_fill,
            );
            ui.painter().text(
                custom_resp.rect.center(),
                Align2::CENTER_CENTER,
                s.custom,
                FontId::proportional(12.0),
                if custom_selected {
                    palette.dig_accent
                } else {
                    palette.text_primary
                },
            );
            if custom_resp.clicked() && !self.settings_open {
                self.custom_open = !self.custom_open;
                if self.custom_open {
                    self.sync_custom_buffers();
                }
            }

            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.spacing_mut().item_spacing.x = 4.0;

                // Settings gear button
                let settings_resp = self.draw_bevel_button(
                    ui,
                    palette,
                    Vec2::splat(icon_btn_size),
                    self.settings_open,
                    None,
                );
                icons::draw_settings_icon(
                    ui.painter(),
                    settings_resp.rect.center(),
                    16.0,
                    palette.text_primary,
                );
                if settings_resp.on_hover_text(s.tooltip_settings).clicked() {
                    self.custom_open = false;
                    self.settings_open = !self.settings_open;
                }

                // Quick theme cycle button (Dark -> OLED -> Light)
                let theme_resp = self.draw_bevel_button(
                    ui,
                    palette,
                    Vec2::splat(icon_btn_size),
                    false,
                    None,
                );
                icons::draw_theme_icon(
                    ui.painter(),
                    theme_resp.rect.center(),
                    16.0,
                    self.settings.theme,
                    palette.text_primary,
                    palette.surface,
                );
                if theme_resp.on_hover_text(s.tooltip_theme).clicked() && !self.any_modal_open() {
                    self.settings.theme.toggle();
                    self.settings.theme.palette().apply_to_ctx(ui.ctx());
                    self.settings.save();
                }

                // Compact Fit button when zoomed in
                if show_fit {
                    let fit_resp = self.draw_bevel_button(
                        ui,
                        palette,
                        Vec2::splat(icon_btn_size),
                        false,
                        None,
                    );
                    icons::draw_fit_icon(
                        ui.painter(),
                        fit_resp.rect.center(),
                        15.0,
                        palette.dig_accent,
                    );
                    if fit_resp.on_hover_text(s.tooltip_fit).clicked() && !self.any_modal_open() {
                        self.viewport.request_fit();
                    }
                }
            });
        });
    }

    fn render_classic_status_bar(&mut self, ui: &mut Ui, palette: &ThemePalette, s: &Strings) {
        let bar_w = ui.available_width();
        let bar_h = 52.0;
        let (bar_rect, _) = ui.allocate_exact_size(vec2(bar_w, bar_h), Sense::hover());

        icons::draw_bevel_rect(
            ui.painter(),
            bar_rect,
            3.0,
            palette.bevel_light,
            palette.bevel_dark,
            palette.chassis_bg,
            false,
        );

        let inner = bar_rect.shrink(8.0);
        let led_size = vec2(66.0, 34.0);
        let smiley_size = Vec2::splat(38.0);

        // Left: 3-digit 7-segment mine counter
        let mine_led_rect = Rect::from_min_size(
            Pos2::new(inner.min.x, inner.center().y - led_size.y * 0.5),
            led_size,
        );
        icons::draw_bevel_rect(
            ui.painter(),
            mine_led_rect.expand(2.0),
            2.0,
            palette.bevel_light,
            palette.bevel_dark,
            palette.led_bg,
            false,
        );
        icons::draw_seven_segment_display(
            ui.painter(),
            mine_led_rect,
            self.board.remaining_mines(),
            palette.led_bg,
            palette.led_off,
            palette.led_on,
        );

        // Right: 3-digit 7-segment elapsed timer
        let time_led_rect = Rect::from_min_size(
            Pos2::new(inner.max.x - led_size.x, inner.center().y - led_size.y * 0.5),
            led_size,
        );
        icons::draw_bevel_rect(
            ui.painter(),
            time_led_rect.expand(2.0),
            2.0,
            palette.bevel_light,
            palette.bevel_dark,
            palette.led_bg,
            false,
        );
        icons::draw_seven_segment_display(
            ui.painter(),
            time_led_rect,
            self.elapsed_secs() as isize,
            palette.led_bg,
            palette.led_off,
            palette.led_on,
        );

        // Center cluster: [Replay] hugging the left of centered [Smiley] at matching height (38px)
        let smiley_rect = Rect::from_center_size(inner.center(), smiley_size);
        let can_replay = self.board.can_replay();
        let replay_fg = if can_replay {
            palette.text_primary
        } else {
            palette.text_muted
        };
        let side_gap = 6.0;
        let max_replay_w =
            (smiley_rect.min.x - mine_led_rect.max.x - side_gap * 2.0 - 4.0).max(smiley_size.x);
        let icon_size = 14.0;
        let icon_gap = 6.0;
        let pad_x = 10.0;
        let label_galley = ui.painter().layout_no_wrap(
            s.replay_board.to_owned(),
            FontId::proportional(12.0),
            replay_fg,
        );
        let label_size = label_galley.size();
        let content_w = icon_size + icon_gap + label_size.x;
        let show_label = (content_w + pad_x * 2.0) <= max_replay_w;
        let replay_w = if show_label {
            (content_w + pad_x * 2.0).ceil()
        } else {
            smiley_size.x
        };

        let replay_rect = Rect::from_center_size(
            Pos2::new(
                smiley_rect.min.x - side_gap - replay_w * 0.5,
                inner.center().y,
            ),
            vec2(replay_w, smiley_size.y),
        );
        let replay_resp = ui.interact(
            replay_rect,
            Id::unique("btn_replay_board"),
            if can_replay {
                Sense::click()
            } else {
                Sense::hover()
            },
        );
        let replay_down =
            can_replay && !self.any_modal_open() && replay_resp.is_pointer_button_down_on();
        icons::draw_bevel_rect(
            ui.painter(),
            replay_rect,
            3.0,
            palette.bevel_light,
            palette.bevel_dark,
            palette.surface,
            !replay_down,
        );
        let replay_shift = if replay_down {
            vec2(1.0, 1.0)
        } else {
            Vec2::ZERO
        };
        if show_label {
            let start_x = replay_rect.center().x - content_w * 0.5;
            icons::draw_replay_icon(
                ui.painter(),
                pos2(start_x + icon_size * 0.5, replay_rect.center().y) + replay_shift,
                icon_size,
                replay_fg,
            );
            ui.painter().galley(
                pos2(
                    start_x + icon_size + icon_gap,
                    replay_rect.center().y - label_size.y * 0.5,
                ) + replay_shift,
                label_galley,
                replay_fg,
            );
        } else {
            icons::draw_replay_icon(
                ui.painter(),
                replay_rect.center() + replay_shift,
                16.0,
                replay_fg,
            );
        }
        if replay_resp.on_hover_text(s.tooltip_replay_board).clicked()
            && can_replay
            && !self.any_modal_open()
        {
            self.replay_game();
        }

        // Center: Classic reactive 3D bevel smiley reset button
        let smiley_resp = ui.interact(smiley_rect, Id::unique("smiley_reset"), Sense::click());
        let smiley_down = !self.any_modal_open() && smiley_resp.is_pointer_button_down_on();
        icons::draw_bevel_rect(
            ui.painter(),
            smiley_rect,
            3.0,
            palette.bevel_light,
            palette.bevel_dark,
            palette.surface,
            !smiley_down,
        );
        let mood = self.current_smiley_mood();
        let center_shift = if smiley_down { vec2(1.0, 1.0) } else { Vec2::ZERO };
        icons::draw_smiley(
            ui.painter(),
            smiley_rect.center() + center_shift,
            12.0,
            mood,
            palette.smiley_fill,
            palette.smiley_outline,
        );
        if smiley_resp.on_hover_text(s.tooltip_new_game).clicked() && !self.any_modal_open() {
            self.reset_game(self.board.difficulty(), Some(ui.ctx()));
        }
    }

    fn render_board_canvas(&mut self, ui: &mut Ui, palette: &ThemePalette, s: &Strings) {
        egui::CentralPanel::default()
            .frame(Frame::NONE.fill(palette.chassis_bg))
            .show(ui, |ui| {
                let avail = ui.available_size();
                let (rect, response) = ui.allocate_exact_size(avail, Sense::click_and_drag());
                let cols = self.board.cols();
                let rows = self.board.rows();

                self.viewport.ensure_fitted(rect, cols, rows);

                let now = ui.input(|i| i.time);
                if !self.any_modal_open() {
                    let actions = self.viewport.handle_input(ui, &response, rect, cols, rows);
                    for action in actions {
                        self.handle_board_action(action, now);
                    }
                }

                if let Some((_, ts)) = self.chord_hint {
                    if now - ts > 0.25 {
                        self.chord_hint = None;
                    } else {
                        ui.ctx().request_repaint();
                    }
                }

                self.paint_board(ui, rect, palette);

                if self.board.status() == GameStatus::Won {
                    self.render_status_banner(ui, rect, palette, s);
                } else if self.board.status() == GameStatus::Ready {
                    self.render_ready_hint(ui, rect, palette, s);
                }
            });
    }

    fn is_chord_previewed(&self, col: usize, row: usize) -> bool {
        let Some((cc, cr)) = self.viewport.chord_preview_cell() else {
            return false;
        };
        col.abs_diff(cc) <= 1 && row.abs_diff(cr) <= 1
    }

    fn paint_board(&self, ui: &Ui, rect: Rect, palette: &ThemePalette) {
        let painter = ui.painter_at(rect);
        let cols = self.board.cols();
        let rows = self.board.rows();
        let cell_size = self.viewport.cell_size();
        let bevel_t = (cell_size * 0.115).clamp(2.0, 4.5);

        let board_rect = self.viewport.board_rect(rect, cols, rows);
        icons::draw_bevel_rect(
            &painter,
            board_rect.expand(4.0),
            4.0,
            palette.bevel_light,
            palette.bevel_dark,
            palette.cell_revealed,
            false,
        );

        let pressed = if self.board.is_finished() || self.any_modal_open() {
            None
        } else {
            self.viewport.pressed_cell()
        };
        let chord_hint_cell = self.chord_hint.map(|(cell, _)| cell);

        let (col_range, row_range) = self.viewport.visible_cell_range(rect, cols, rows);

        for r in row_range {
            for c in col_range.clone() {
                let Some(cell) = self.board.cell(c, r) else {
                    continue;
                };
                let tile = self.viewport.cell_rect(rect, cols, rows, c, r);

                let is_detonated = matches!(
                    self.board.status(),
                    GameStatus::Lost { detonated } if detonated == (c, r)
                );

                match cell.state {
                    CellState::Hidden => {
                        let depressed = pressed == Some((c, r))
                            || (!self.board.is_finished()
                                && !self.any_modal_open()
                                && self.is_chord_previewed(c, r));
                        if depressed {
                            painter.rect_filled(tile, 0.0, palette.cell_revealed);
                            painter.rect_stroke(
                                tile,
                                0.0,
                                Stroke::new(1.0, palette.cell_grid_line),
                                StrokeKind::Inside,
                            );
                        } else {
                            icons::draw_bevel_rect(
                                &painter,
                                tile,
                                bevel_t,
                                palette.bevel_light,
                                palette.bevel_dark,
                                palette.cell_hidden,
                                true,
                            );
                        }
                    }
                    CellState::Flagged => {
                        if self.board.is_finished() {
                            icons::draw_finished_flag_cell(&painter, tile, cell.has_mine, palette);
                        } else {
                            icons::draw_bevel_rect(
                                &painter,
                                tile,
                                bevel_t,
                                palette.bevel_light,
                                palette.bevel_dark,
                                palette.cell_hidden,
                                true,
                            );
                            icons::draw_flag(
                                &painter,
                                tile.center(),
                                tile.width() * 0.56,
                                palette.flag_pole,
                                palette.flag_accent,
                            );
                        }
                    }
                    CellState::Revealed => {
                        let fill = if is_detonated {
                            palette.cell_mine_exploded
                        } else {
                            palette.cell_revealed
                        };
                        painter.rect_filled(tile, 0.0, fill);
                        let border_color = if chord_hint_cell == Some((c, r)) {
                            palette.flag_accent
                        } else {
                            palette.cell_grid_line
                        };
                        painter.rect_stroke(
                            tile,
                            0.0,
                            Stroke::new(1.0, border_color),
                            StrokeKind::Inside,
                        );

                        if cell.has_mine {
                            let mine_color = if is_detonated {
                                Color32::WHITE
                            } else {
                                palette.mine_body
                            };
                            icons::draw_mine(
                                &painter,
                                tile.center(),
                                tile.width() * 0.30,
                                mine_color,
                                fill,
                            );
                        } else if cell.adjacent_mines > 0 {
                            icons::draw_classic_digit(
                                &painter,
                                tile,
                                cell.adjacent_mines,
                                palette.number_color(cell.adjacent_mines),
                            );
                        }
                    }
                }
            }
        }
    }

    fn render_ready_hint(&self, ui: &Ui, rect: Rect, palette: &ThemePalette, s: &Strings) {
        let hint_rect = Rect::from_center_size(
            Pos2::new(rect.center().x, rect.bottom() - 22.0),
            vec2((rect.width() - 20.0).min(420.0), 24.0),
        );
        icons::draw_bevel_rect(
            ui.painter(),
            hint_rect,
            1.5,
            palette.bevel_light,
            palette.bevel_dark,
            palette.surface.gamma_multiply(0.95),
            true,
        );
        ui.painter().text(
            hint_rect.center(),
            Align2::CENTER_CENTER,
            s.ready_hint_desktop,
            FontId::proportional(11.0),
            palette.text_primary,
        );
    }

    fn render_status_banner(
        &mut self,
        ui: &mut Ui,
        rect: Rect,
        palette: &ThemePalette,
        s: &Strings,
    ) {
        if self.banner_dismissed || self.board.status() != GameStatus::Won {
            return;
        }

        let secs = self.elapsed_secs();
        let record_suffix = if self.last_win_new_record {
            format!("  •  {}", s.new_record)
        } else {
            String::new()
        };
        let title = format!("{}  {:02}:{:02}{record_suffix}", s.you_win, secs / 60, secs % 60);
        let accent = palette.win_accent;

        let banner_w = (rect.width() - 24.0).min(340.0);
        let banner_rect = Rect::from_center_size(
            Pos2::new(rect.center().x, rect.bottom() - 22.0),
            vec2(banner_w, 30.0),
        );
        icons::draw_bevel_rect(
            ui.painter(),
            banner_rect,
            2.0,
            palette.bevel_light,
            palette.bevel_dark,
            palette.surface,
            true,
        );

        let dismiss_resp = ui.interact(banner_rect, Id::unique("result_banner"), Sense::click());
        ui.painter().text(
            pos2(banner_rect.min.x + 12.0, banner_rect.center().y),
            Align2::LEFT_CENTER,
            title,
            FontId::proportional(12.5),
            accent,
        );
        ui.painter().text(
            pos2(banner_rect.max.x - 12.0, banner_rect.center().y),
            Align2::RIGHT_CENTER,
            "×",
            FontId::proportional(14.0),
            palette.text_muted,
        );
        if dismiss_resp.clicked() && !self.any_modal_open() {
            self.banner_dismissed = true;
        }
    }

    fn sync_custom_buffers(&mut self) {
        self.custom_cols_buf = self.custom_cols.to_string();
        self.custom_rows_buf = self.custom_rows.to_string();
        self.custom_mines_buf = self.custom_mines.to_string();
    }

    fn commit_numeric_input(buf: &mut String, value: &mut usize, min: usize, max: usize) {
        buf.retain(|c| c.is_ascii_digit());
        if let Ok(parsed) = buf.parse::<usize>() {
            *value = parsed.clamp(min, max);
        } else {
            *value = (*value).clamp(min, max);
        }
        *buf = value.to_string();
    }

    fn render_custom_modal(&mut self, ui: &Ui, palette: &ThemePalette, s: &Strings) {
        if !self.custom_open {
            return;
        }

        let ctx = ui.ctx();
        let screen = ctx.content_rect();

        Area::new(Id::unique("custom_scrim"))
            .order(Order::Foreground)
            .fixed_pos(screen.min)
            .show(ctx, |ui| {
                let (scrim_rect, scrim_resp) =
                    ui.allocate_exact_size(screen.size(), Sense::click());
                ui.painter()
                    .rect_filled(scrim_rect, 0.0, Color32::from_black_alpha(150));
                if scrim_resp.clicked() {
                    self.custom_open = false;
                }
            });

        let modal_w = (screen.width() - 32.0).min(336.0);
        let inner_w = (modal_w - 32.0).max(200.0);
        let max_scroll_h = (screen.height() - 56.0).max(160.0);

        let max_mines = (self.custom_cols * self.custom_rows).saturating_sub(9).max(1);
        self.custom_mines = self.custom_mines.clamp(1, max_mines);
        let enter_pressed = ctx.input(|i| i.key_pressed(Key::Enter));

        Area::new(Id::unique("custom_dialog"))
            .order(Order::Tooltip)
            .anchor(Align2::CENTER_CENTER, Vec2::ZERO)
            .show(ctx, |ui| {
                let bg_idx = ui.painter().add(Shape::Noop);
                let frame_resp = Frame::NONE.inner_margin(Margin::same(16)).show(ui, |ui| {
                    ui.set_width(inner_w);
                    ScrollArea::vertical()
                        .max_height(max_scroll_h)
                        .auto_shrink([false, true])
                        .show(ui, |ui| {
                            ui.set_width(inner_w);
                            ui.spacing_mut().item_spacing.y = 0.0;
                            ui.vertical(|ui| {
                                ui.horizontal(|ui| {
                                    ui.label(
                                        RichText::new(s.custom)
                                            .size(16.5)
                                            .color(palette.text_primary),
                                    );
                                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                        let (close_rect, close_resp) = ui.allocate_exact_size(
                                            Vec2::splat(28.0),
                                            Sense::click(),
                                        );
                                        let down = close_resp.is_pointer_button_down_on();
                                        icons::draw_bevel_rect(
                                            ui.painter(),
                                            close_rect,
                                            2.0,
                                            palette.bevel_light,
                                            palette.bevel_dark,
                                            palette.surface,
                                            !down,
                                        );
                                        icons::draw_close_icon(
                                            ui.painter(),
                                            close_rect.center(),
                                            14.0,
                                            palette.text_primary,
                                        );
                                        if close_resp.on_hover_text(s.close).clicked() {
                                            self.custom_open = false;
                                        }
                                    });
                                });

                                ui.add_space(12.0);
                                ui.label(
                                    RichText::new(s.presets_label)
                                        .size(11.5)
                                        .color(palette.text_muted),
                                );
                                ui.add_space(6.0);

                                let preset_gap = 6.0;
                                let preset_w = ((inner_w - preset_gap * 2.0) / 3.0).floor();
                                let preset_h = 38.0;
                                let preset_rows: Vec<_> = CUSTOM_PRESETS.chunks(3).collect();
                                let preset_row_count = preset_rows.len();

                                for (row_idx, row_presets) in preset_rows.into_iter().enumerate() {
                                    ui.horizontal(|ui| {
                                        ui.spacing_mut().item_spacing.x = preset_gap;
                                        for &(cols, rows, mines) in row_presets {
                                            let selected = self.custom_cols == cols
                                                && self.custom_rows == rows
                                                && self.custom_mines == mines;
                                            let fill = if selected {
                                                palette.cell_revealed
                                            } else {
                                                palette.surface
                                            };
                                            let (pr, presp) = ui.allocate_exact_size(
                                                vec2(preset_w, preset_h),
                                                Sense::click(),
                                            );
                                            let pressed =
                                                selected || presp.is_pointer_button_down_on();
                                            icons::draw_bevel_rect(
                                                ui.painter(),
                                                pr,
                                                2.0,
                                                palette.bevel_light,
                                                palette.bevel_dark,
                                                fill,
                                                !pressed,
                                            );

                                            let top_color = if selected {
                                                palette.dig_accent
                                            } else {
                                                palette.text_primary
                                            };
                                            ui.painter().text(
                                                pos2(pr.center().x, pr.min.y + 12.0),
                                                Align2::CENTER_CENTER,
                                                format!("{cols}×{rows}"),
                                                FontId::proportional(12.0),
                                                top_color,
                                            );

                                            let mine_galley = ui.painter().layout_no_wrap(
                                                mines.to_string(),
                                                FontId::proportional(10.5),
                                                palette.text_muted,
                                            );
                                            let mine_text_size = mine_galley.size();
                                            let mine_icon_r = 4.2;
                                            let pair_w =
                                                mine_icon_r * 2.0 + 4.0 + mine_text_size.x;
                                            let pair_x = pr.center().x - pair_w * 0.5;
                                            let sub_y = pr.min.y + 27.0;
                                            icons::draw_mine(
                                                ui.painter(),
                                                pos2(pair_x + mine_icon_r, sub_y),
                                                mine_icon_r,
                                                palette.mine_body,
                                                fill,
                                            );
                                            ui.painter().galley(
                                                pos2(
                                                    pair_x + mine_icon_r * 2.0 + 4.0,
                                                    sub_y - mine_text_size.y * 0.5,
                                                ),
                                                mine_galley,
                                                palette.text_muted,
                                            );

                                            if presp.clicked() {
                                                self.custom_cols = cols;
                                                self.custom_rows = rows;
                                                self.custom_mines = mines;
                                                self.sync_custom_buffers();
                                            }
                                        }
                                    });
                                    if row_idx + 1 < preset_row_count {
                                        ui.add_space(preset_gap);
                                    }
                                }

                                ui.add_space(12.0);
                                Self::render_stepper_row(
                                    ui,
                                    palette,
                                    "custom_cols_input",
                                    s.cols_label,
                                    &mut self.custom_cols,
                                    &mut self.custom_cols_buf,
                                    9,
                                    40,
                                );
                                ui.add_space(8.0);
                                Self::render_stepper_row(
                                    ui,
                                    palette,
                                    "custom_rows_input",
                                    s.rows_label,
                                    &mut self.custom_rows,
                                    &mut self.custom_rows_buf,
                                    9,
                                    24,
                                );
                                ui.add_space(8.0);
                                let new_max =
                                    (self.custom_cols * self.custom_rows).saturating_sub(9).max(1);
                                if self.custom_mines > new_max {
                                    self.custom_mines = new_max;
                                    self.custom_mines_buf = new_max.to_string();
                                }
                                let mines_title = format!("{} (1-{new_max})", s.mines_label);
                                Self::render_stepper_row(
                                    ui,
                                    palette,
                                    "custom_mines_input",
                                    &mines_title,
                                    &mut self.custom_mines,
                                    &mut self.custom_mines_buf,
                                    1,
                                    new_max,
                                );

                                ui.add_space(14.0);
                                let (r, resp) =
                                    ui.allocate_exact_size(vec2(inner_w, 34.0), Sense::click());
                                let down = resp.is_pointer_button_down_on();
                                icons::draw_bevel_rect(
                                    ui.painter(),
                                    r,
                                    2.5,
                                    palette.bevel_light,
                                    palette.bevel_dark,
                                    palette.surface,
                                    !down,
                                );
                                ui.painter().text(
                                    r.center(),
                                    Align2::CENTER_CENTER,
                                    s.apply,
                                    FontId::proportional(13.5),
                                    palette.dig_accent,
                                );
                                if resp.clicked() || enter_pressed {
                                    Self::commit_numeric_input(
                                        &mut self.custom_cols_buf,
                                        &mut self.custom_cols,
                                        9,
                                        40,
                                    );
                                    Self::commit_numeric_input(
                                        &mut self.custom_rows_buf,
                                        &mut self.custom_rows,
                                        9,
                                        24,
                                    );
                                    let final_max = (self.custom_cols * self.custom_rows)
                                        .saturating_sub(9)
                                        .max(1);
                                    Self::commit_numeric_input(
                                        &mut self.custom_mines_buf,
                                        &mut self.custom_mines,
                                        1,
                                        final_max,
                                    );

                                    let diff = Difficulty::custom(
                                        self.custom_cols,
                                        self.custom_rows,
                                        self.custom_mines,
                                    );
                                    self.custom_open = false;
                                    self.reset_game(diff, Some(ctx));
                                }
                            });
                        });
                });
                ui.painter().set(
                    bg_idx,
                    icons::bevel_rect_shape(
                        frame_resp.response.rect,
                        3.0,
                        palette.bevel_light,
                        palette.bevel_dark,
                        palette.chassis_bg,
                        true,
                    ),
                );
            });
    }

    #[allow(clippy::too_many_arguments)]
    fn render_stepper_row(
        ui: &mut Ui,
        palette: &ThemePalette,
        id_salt: &str,
        label: &str,
        value: &mut usize,
        buf: &mut String,
        min: usize,
        max: usize,
    ) {
        ui.horizontal(|ui| {
            ui.label(RichText::new(label).size(12.5).color(palette.text_primary));
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.spacing_mut().item_spacing.x = 6.0;

                let (plus_r, plus_resp) = ui.allocate_exact_size(Vec2::splat(28.0), Sense::click());
                icons::draw_bevel_rect(
                    ui.painter(),
                    plus_r,
                    2.0,
                    palette.bevel_light,
                    palette.bevel_dark,
                    palette.surface,
                    !plus_resp.is_pointer_button_down_on(),
                );
                ui.painter().text(
                    plus_r.center(),
                    Align2::CENTER_CENTER,
                    "+",
                    FontId::proportional(15.0),
                    palette.text_primary,
                );
                if plus_resp.clicked() && *value < max {
                    *value += 1;
                    *buf = value.to_string();
                }

                let (val_r, _) = ui.allocate_exact_size(vec2(52.0, 28.0), Sense::hover());
                icons::draw_bevel_rect(
                    ui.painter(),
                    val_r,
                    1.5,
                    palette.bevel_light,
                    palette.bevel_dark,
                    palette.cell_revealed,
                    false,
                );
                let edit_resp = ui.put(
                    val_r.shrink2(vec2(3.0, 2.0)),
                    egui::TextEdit::singleline(buf)
                        .id(Id::unique(id_salt))
                        .frame(Frame::NONE)
                        .margin(Margin::ZERO)
                        .align(Align2::CENTER_CENTER)
                        .font(FontId::monospace(13.0))
                        .text_color(palette.text_primary)
                        .char_limit(3),
                );
                if edit_resp.changed() {
                    buf.retain(|c| c.is_ascii_digit());
                    if let Ok(parsed) = buf.parse::<usize>()
                        && parsed >= min
                        && parsed <= max
                    {
                        *value = parsed;
                    }
                }
                if edit_resp.lost_focus() {
                    Self::commit_numeric_input(buf, value, min, max);
                }

                let (minus_r, minus_resp) =
                    ui.allocate_exact_size(Vec2::splat(28.0), Sense::click());
                icons::draw_bevel_rect(
                    ui.painter(),
                    minus_r,
                    2.0,
                    palette.bevel_light,
                    palette.bevel_dark,
                    palette.surface,
                    !minus_resp.is_pointer_button_down_on(),
                );
                ui.painter().text(
                    minus_r.center(),
                    Align2::CENTER_CENTER,
                    "-",
                    FontId::proportional(15.0),
                    palette.text_primary,
                );
                if minus_resp.clicked() && *value > min {
                    *value -= 1;
                    *buf = value.to_string();
                }
            });
        });
    }

    fn render_settings_modal(&mut self, ui: &Ui, palette: &ThemePalette, s: &Strings) {
        if !self.settings_open {
            return;
        }

        let ctx = ui.ctx();
        let screen = ctx.content_rect();

        Area::new(Id::unique("settings_scrim"))
            .order(Order::Foreground)
            .fixed_pos(screen.min)
            .show(ctx, |ui| {
                let (scrim_rect, scrim_resp) =
                    ui.allocate_exact_size(screen.size(), Sense::click());
                ui.painter()
                    .rect_filled(scrim_rect, 0.0, Color32::from_black_alpha(150));
                if scrim_resp.clicked() {
                    self.settings_open = false;
                }
            });

        let modal_w = (screen.width() - 28.0).min(360.0);
        let inner_w = (modal_w - 32.0).max(200.0);
        let max_scroll_h = (screen.height() - 56.0).max(160.0);

        Area::new(Id::unique("settings_dialog"))
            .order(Order::Tooltip)
            .anchor(Align2::CENTER_CENTER, Vec2::ZERO)
            .show(ctx, |ui| {
                let bg_idx = ui.painter().add(Shape::Noop);
                let frame_resp = Frame::NONE.inner_margin(Margin::same(16)).show(ui, |ui| {
                    ui.set_width(inner_w);
                    ScrollArea::vertical()
                        .max_height(max_scroll_h)
                        .auto_shrink([false, true])
                        .show(ui, |ui| {
                            ui.set_width(inner_w);
                            ui.spacing_mut().item_spacing.y = 0.0;
                            ui.vertical(|ui| {
                                // Header row
                                ui.horizontal(|ui| {
                                    ui.label(
                                        RichText::new(s.settings_title)
                                            .size(16.5)
                                            .color(palette.text_primary),
                                    );
                                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                        let (close_rect, close_resp) = ui.allocate_exact_size(
                                            Vec2::splat(28.0),
                                            Sense::click(),
                                        );
                                        let down = close_resp.is_pointer_button_down_on();
                                        icons::draw_bevel_rect(
                                            ui.painter(),
                                            close_rect,
                                            2.0,
                                            palette.bevel_light,
                                            palette.bevel_dark,
                                            palette.surface,
                                            !down,
                                        );
                                        icons::draw_close_icon(
                                            ui.painter(),
                                            close_rect.center(),
                                            14.0,
                                            palette.text_primary,
                                        );
                                        if close_resp.on_hover_text(s.close).clicked() {
                                            self.settings_open = false;
                                        }
                                    });
                                });

                                ui.add_space(12.0);

                                // Theme section (Dark | OLED | Light)
                                ui.label(
                                    RichText::new(s.theme_label)
                                        .size(12.5)
                                        .color(palette.text_muted),
                                );
                                ui.add_space(6.0);
                                ui.horizontal(|ui| {
                                    ui.spacing_mut().item_spacing.x = 6.0;
                                    let btn_w = ((inner_w - 12.0) / 3.0).max(60.0);
                                    for (mode, label) in [
                                        (ThemeMode::Dark, s.theme_dark),
                                        (ThemeMode::Oled, s.theme_oled),
                                        (ThemeMode::Light, s.theme_light),
                                    ] {
                                        let selected = self.settings.theme == mode;
                                        let (r, resp) = ui.allocate_exact_size(
                                            vec2(btn_w, 34.0),
                                            Sense::click(),
                                        );
                                        let pressed = selected || resp.is_pointer_button_down_on();
                                        let fill = if selected {
                                            palette.cell_revealed
                                        } else {
                                            palette.surface
                                        };
                                        icons::draw_bevel_rect(
                                            ui.painter(),
                                            r,
                                            2.0,
                                            palette.bevel_light,
                                            palette.bevel_dark,
                                            fill,
                                            !pressed,
                                        );
                                        ui.painter().text(
                                            r.center(),
                                            Align2::CENTER_CENTER,
                                            label,
                                            FontId::proportional(13.0),
                                            if selected {
                                                palette.dig_accent
                                            } else {
                                                palette.text_primary
                                            },
                                        );
                                        if resp.clicked() && !selected {
                                            self.settings.theme = mode;
                                            self.settings.theme.palette().apply_to_ctx(ui.ctx());
                                            self.settings.save();
                                        }
                                    }
                                });

                                ui.add_space(12.0);

                                // Language section
                                ui.label(
                                    RichText::new(s.language_label)
                                        .size(12.5)
                                        .color(palette.text_muted),
                                );
                                ui.add_space(6.0);
                                let col_w = ((inner_w - 8.0) * 0.5).max(80.0);
                                let lang_pairs: Vec<_> = Language::ALL.chunks(2).collect();
                                let lang_row_count = lang_pairs.len();
                                for (row_idx, pair) in lang_pairs.into_iter().enumerate() {
                                    ui.horizontal(|ui| {
                                        ui.spacing_mut().item_spacing.x = 8.0;
                                        for &lang in pair {
                                            let selected = self.settings.language == lang;
                                            let (r, resp) = ui.allocate_exact_size(
                                                vec2(col_w, 32.0),
                                                Sense::click(),
                                            );
                                            let pressed =
                                                selected || resp.is_pointer_button_down_on();
                                            let fill = if selected {
                                                palette.cell_revealed
                                            } else {
                                                palette.surface
                                            };
                                            icons::draw_bevel_rect(
                                                ui.painter(),
                                                r,
                                                2.0,
                                                palette.bevel_light,
                                                palette.bevel_dark,
                                                fill,
                                                !pressed,
                                            );
                                            ui.painter().text(
                                                r.center(),
                                                Align2::CENTER_CENTER,
                                                lang.native_name(),
                                                FontId::proportional(13.0),
                                                if selected {
                                                    palette.dig_accent
                                                } else {
                                                    palette.text_primary
                                                },
                                            );
                                            if resp.clicked() && !selected {
                                                self.settings.language = lang;
                                                self.settings.save();
                                            }
                                        }
                                    });
                                    if row_idx + 1 < lang_row_count {
                                        ui.add_space(6.0);
                                    }
                                }

                                ui.add_space(12.0);

                                // Best Times section
                                ui.label(
                                    RichText::new(s.best_times_title)
                                        .size(12.5)
                                        .color(palette.text_muted),
                                );
                                ui.add_space(5.0);
                                let fmt_best = |v: Option<u64>| match v {
                                    Some(sec) => format!("{:02}:{:02}", sec / 60, sec % 60),
                                    None => "--:--".to_owned(),
                                };
                                ui.horizontal_wrapped(|ui| {
                                    ui.spacing_mut().item_spacing = vec2(12.0, 4.0);
                                    for (label, best) in [
                                        (s.easy, fmt_best(self.settings.best_easy)),
                                        (s.medium, fmt_best(self.settings.best_medium)),
                                        (s.hard, fmt_best(self.settings.best_hard)),
                                    ] {
                                        ui.label(
                                            RichText::new(format!("{label}: {best}"))
                                                .size(12.0)
                                                .color(palette.text_primary),
                                        );
                                    }
                                });

                                ui.add_space(10.0);
                                ui.label(
                                    RichText::new(s.shortcuts_hint)
                                        .size(11.0)
                                        .color(palette.text_muted),
                                );
                                ui.add_space(5.0);
                                ui.label(
                                    RichText::new(format!(
                                        "Minesweeper RS v{} • {}",
                                        env!("CARGO_PKG_VERSION"),
                                        s.license_label
                                    ))
                                    .size(11.0)
                                    .color(palette.text_muted),
                                );
                            });
                        });
                });
                ui.painter().set(
                    bg_idx,
                    icons::bevel_rect_shape(
                        frame_resp.response.rect,
                        3.0,
                        palette.bevel_light,
                        palette.bevel_dark,
                        palette.chassis_bg,
                        true,
                    ),
                );
            });
    }
}

impl eframe::App for MinesweeperApp {
    fn clear_color(&self, _visuals: &egui::Visuals) -> [f32; 4] {
        self.settings
            .theme
            .palette()
            .chassis_bg
            .to_normalized_gamma_f32()
    }

    fn ui(&mut self, ui: &mut Ui, _frame: &mut eframe::Frame) {
        self.handle_shortcuts(ui.ctx());

        let palette = self.settings.theme.palette();
        let s = self.settings.language.strings();

        if self.board.status() == GameStatus::Playing {
            ui.ctx().request_repaint_after(Duration::from_millis(200));
        }

        self.render_top_hud(ui, &palette, s);
        self.render_board_canvas(ui, &palette, s);
        self.render_custom_modal(ui, &palette, s);
        self.render_settings_modal(ui, &palette, s);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn custom_presets_are_all_within_valid_bounds() {
        for &(cols, rows, mines) in &CUSTOM_PRESETS {
            assert!((9..=40).contains(&cols));
            assert!((9..=24).contains(&rows));
            let max_mines = (cols * rows).saturating_sub(9).max(1);
            assert!((1..=max_mines).contains(&mines));
            assert_eq!(
                Difficulty::custom(cols, rows, mines),
                Difficulty::Custom { cols, rows, mines }
            );
        }
    }

    #[test]
    fn commit_numeric_input_clamps_and_normalizes_text() {
        let mut val = 20;
        let mut buf = "2a8".to_owned();
        MinesweeperApp::commit_numeric_input(&mut buf, &mut val, 9, 40);
        assert_eq!(val, 28);
        assert_eq!(buf, "28");

        buf = "999".to_owned();
        MinesweeperApp::commit_numeric_input(&mut buf, &mut val, 9, 40);
        assert_eq!(val, 40);
        assert_eq!(buf, "40");

        buf = "2".to_owned();
        MinesweeperApp::commit_numeric_input(&mut buf, &mut val, 9, 40);
        assert_eq!(val, 9);
        assert_eq!(buf, "9");

        buf = String::new();
        MinesweeperApp::commit_numeric_input(&mut buf, &mut val, 9, 40);
        assert_eq!(val, 9);
        assert_eq!(buf, "9");
    }
}
