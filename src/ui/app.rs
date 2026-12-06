use std::time::{Duration, Instant};

use egui::{
    Align, Align2, Area, Color32, FontId, Frame, Id, Layout, Margin, Order, Panel, Pos2, Rect,
    RichText, Sense, Stroke, StrokeKind, Ui, Vec2, vec2,
};

use crate::game::{Board, CellState, Difficulty, GameStatus, RevealOutcome};

use super::i18n::{Language, Strings};
use super::icons::{self, SmileyMood};
use super::theme::{ThemeMode, ThemePalette};
use super::viewport::{BoardAction, BoardViewport, InteractionMode};

/// Main Minesweeper application implementing `eframe::App` (egui 0.38+).
pub struct MinesweeperApp {
    board: Board,
    theme: ThemeMode,
    language: Language,
    mode: InteractionMode,
    viewport: BoardViewport,
    settings_open: bool,
    started_at: Option<Instant>,
    finished_elapsed: Option<Duration>,
    chord_hint: Option<((usize, usize), f64)>,
}

impl MinesweeperApp {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        let theme = ThemeMode::Dark;
        theme.palette().apply_to_ctx(&cc.egui_ctx);
        Self {
            board: Board::new(Difficulty::Easy),
            theme,
            language: Language::En,
            mode: InteractionMode::Dig,
            viewport: BoardViewport::default(),
            settings_open: false,
            started_at: None,
            finished_elapsed: None,
            chord_hint: None,
        }
    }

    fn reset_game(&mut self, difficulty: Difficulty) {
        self.board.reset(difficulty);
        self.started_at = None;
        self.finished_elapsed = None;
        self.chord_hint = None;
        self.viewport.request_fit();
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
        }
    }

    fn current_smiley_mood(&self) -> SmileyMood {
        match self.board.status() {
            GameStatus::Won => SmileyMood::Cool,
            GameStatus::Lost { .. } => SmileyMood::Dead,
            GameStatus::Ready | GameStatus::Playing => {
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

    fn handle_board_action(&mut self, action: BoardAction, now: f64) {
        if self.board.is_finished() {
            return;
        }

        let was_ready = self.board.status() == GameStatus::Ready;

        match action {
            BoardAction::TapCell(col, row) => {
                let Some(cell) = self.board.cell(col, row).copied() else {
                    return;
                };

                if cell.state == CellState::Revealed {
                    let outcome = self.board.chord(col, row);
                    if outcome == RevealOutcome::NoOp && cell.adjacent_mines > 0 {
                        self.chord_hint = Some(((col, row), now));
                    }
                    self.sync_timer_after_action(was_ready);
                } else {
                    match self.mode {
                        InteractionMode::Dig => {
                            self.board.reveal(col, row);
                            self.sync_timer_after_action(was_ready);
                        }
                        InteractionMode::Flag => {
                            self.board.toggle_flag(col, row);
                        }
                    }
                }
            }
            BoardAction::LongPressFlag(col, row) | BoardAction::SecondaryFlag(col, row) => {
                self.board.toggle_flag(col, row);
            }
        }
    }

    fn sync_timer_after_action(&mut self, was_ready: bool) {
        match self.board.status() {
            GameStatus::Playing if was_ready => {
                self.started_at = Some(Instant::now());
                self.finished_elapsed = None;
            }
            GameStatus::Won | GameStatus::Lost { .. } => {
                if let Some(start) = self.started_at {
                    self.finished_elapsed = Some(start.elapsed());
                } else {
                    self.finished_elapsed = Some(Duration::ZERO);
                }
            }
            _ => {}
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
        let pressed = sunken || (!self.settings_open && resp.is_pointer_button_down_on());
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
        let top_inset = if cfg!(target_os = "android") { 28.0 } else { 8.0 };

        Panel::top("top_hud")
            .show_separator_line(false)
            .frame(
                Frame::NONE
                    .fill(palette.chassis_bg)
                    .inner_margin(Margin {
                        left: 10,
                        right: 10,
                        top: top_inset as i8,
                        bottom: 6,
                    }),
            )
            .show(ui, |ui| {
                ui.vertical(|ui| {
                    // Row 1: Difficulty bevel tabs + Theme & Settings buttons
                    self.render_utility_bar(ui, palette, s);

                    ui.add_space(8.0);

                    // Row 2: Classic sunken status bar with 7-segment LEDs & reactive smiley
                    self.render_classic_status_bar(ui, palette, s);
                });
            });
    }

    fn render_utility_bar(&mut self, ui: &mut Ui, palette: &ThemePalette, s: &Strings) {
        let current = self.board.difficulty();
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 5.0;
            let icon_btn_size = 34.0;
            let right_reserved = icon_btn_size * 2.0 + 16.0;
            let tab_w = ((ui.available_width() - right_reserved - 10.0) / 3.0).max(56.0);

            for diff in Difficulty::ALL {
                let selected = diff == current;
                let fill = if selected {
                    Some(palette.cell_revealed)
                } else {
                    None
                };
                let resp =
                    self.draw_bevel_button(ui, palette, vec2(tab_w, 32.0), selected, fill);
                let rect = resp.rect;
                let text_color = if selected {
                    palette.dig_accent
                } else {
                    palette.text_primary
                };
                ui.painter().text(
                    rect.center(),
                    Align2::CENTER_CENTER,
                    Self::difficulty_label(s, diff),
                    FontId::proportional(13.0),
                    text_color,
                );
                if resp.clicked() && !selected && !self.settings_open {
                    self.reset_game(diff);
                }
            }

            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.spacing_mut().item_spacing.x = 5.0;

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
                    18.0,
                    palette.text_primary,
                );
                if settings_resp.on_hover_text(s.tooltip_settings).clicked() {
                    self.settings_open = !self.settings_open;
                }

                // Quick theme toggle button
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
                    18.0,
                    self.theme,
                    palette.text_primary,
                    palette.surface,
                );
                if theme_resp.on_hover_text(s.tooltip_theme).clicked() && !self.settings_open {
                    self.theme.toggle();
                    self.theme.palette().apply_to_ctx(ui.ctx());
                }
            });
        });
    }

    fn render_classic_status_bar(&mut self, ui: &mut Ui, palette: &ThemePalette, s: &Strings) {
        let bar_w = ui.available_width();
        let bar_h = 54.0;
        let (bar_rect, _) = ui.allocate_exact_size(vec2(bar_w, bar_h), Sense::hover());

        // Classic sunken outer chassis bezel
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
        let led_size = vec2(68.0, 36.0);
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

        // Center: Reactive 3D bevel smiley reset button
        let smiley_rect = Rect::from_center_size(inner.center(), smiley_size);
        let smiley_resp = ui.interact(smiley_rect, Id::unique("smiley_reset"), Sense::click());
        let smiley_down = !self.settings_open && smiley_resp.is_pointer_button_down_on();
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
        if smiley_resp.on_hover_text(s.tooltip_new_game).clicked() && !self.settings_open {
            self.reset_game(self.board.difficulty());
        }
    }

    fn render_bottom_bar(&mut self, ui: &mut Ui, palette: &ThemePalette, s: &Strings) {
        let bottom_inset = if cfg!(target_os = "android") { 18.0 } else { 10.0 };

        Panel::bottom("bottom_bar")
            .show_separator_line(false)
            .frame(
                Frame::NONE
                    .fill(palette.chassis_bg)
                    .inner_margin(Margin {
                        left: 10,
                        right: 10,
                        top: 6,
                        bottom: bottom_inset as i8,
                    }),
            )
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 8.0;
                    let total_w = ui.available_width();
                    let fit_w = 88.0;
                    let toggle_w = ((total_w - fit_w - 16.0) * 0.5).max(88.0);
                    let btn_h = 44.0;

                    // Dig mode button
                    if self.draw_mode_bevel_button(
                        ui,
                        palette,
                        vec2(toggle_w, btn_h),
                        self.mode == InteractionMode::Dig,
                        palette.dig_accent,
                        s.dig,
                        |painter, center, color| {
                            icons::draw_dig_icon(painter, center, 17.0, color);
                        },
                    ) && !self.settings_open
                    {
                        self.mode = InteractionMode::Dig;
                    }

                    // Flag mode button
                    if self.draw_mode_bevel_button(
                        ui,
                        palette,
                        vec2(toggle_w, btn_h),
                        self.mode == InteractionMode::Flag,
                        palette.flag_accent,
                        s.flag,
                        |painter, center, color| {
                            icons::draw_flag(painter, center, 17.0, palette.flag_pole, color);
                        },
                    ) && !self.settings_open
                    {
                        self.mode = InteractionMode::Flag;
                    }

                    // Fit / Zoom reset button
                    let fit_resp = self.draw_bevel_button(
                        ui,
                        palette,
                        vec2(fit_w, btn_h),
                        false,
                        None,
                    );
                    let fit_rect = fit_resp.rect;
                    icons::draw_fit_icon(
                        ui.painter(),
                        fit_rect.center() - vec2(20.0, 0.0),
                        15.0,
                        palette.text_primary,
                    );
                    let zoom_pct = (self.viewport.zoom * 100.0).round() as u32;
                    ui.painter().text(
                        fit_rect.center() + vec2(12.0, 0.0),
                        Align2::CENTER_CENTER,
                        format!("{zoom_pct}%"),
                        FontId::proportional(12.5),
                        palette.text_primary,
                    );
                    if fit_resp.on_hover_text(s.tooltip_fit).clicked() && !self.settings_open {
                        self.viewport.request_fit();
                    }
                });
            });
    }

    #[expect(clippy::too_many_arguments)]
    fn draw_mode_bevel_button(
        &self,
        ui: &mut Ui,
        palette: &ThemePalette,
        size: Vec2,
        active: bool,
        accent: Color32,
        label: &str,
        draw_icon: impl FnOnce(&egui::Painter, Pos2, Color32),
    ) -> bool {
        let fill = if active {
            Some(palette.cell_revealed)
        } else {
            None
        };
        let resp = self.draw_bevel_button(ui, palette, size, active, fill);
        let rect = resp.rect;
        let fg = if active { accent } else { palette.text_primary };

        if active {
            let bar = Rect::from_min_max(
                Pos2::new(rect.min.x + 6.0, rect.max.y - 5.5),
                Pos2::new(rect.max.x - 6.0, rect.max.y - 3.0),
            );
            ui.painter().rect_filled(bar, 0.0, accent);
        }

        draw_icon(ui.painter(), rect.center() - vec2(22.0, 0.0), fg);
        ui.painter().text(
            rect.center() + vec2(10.0, 0.0),
            Align2::CENTER_CENTER,
            label,
            FontId::proportional(14.5),
            fg,
        );

        resp.clicked()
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
                if !self.settings_open {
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

                self.paint_board(ui, rect, palette, now);

                if self.board.is_finished() {
                    self.render_status_banner(ui, rect, palette, s);
                } else if self.board.status() == GameStatus::Ready {
                    self.render_ready_hint(ui, rect, palette, s);
                }
            });
    }

    fn paint_board(&self, ui: &Ui, rect: Rect, palette: &ThemePalette, now: f64) {
        let painter = ui.painter_at(rect);
        let cols = self.board.cols();
        let rows = self.board.rows();
        let cell_size = self.viewport.cell_size();
        let bevel_t = (cell_size * 0.115).clamp(2.0, 4.5);

        // Classic sunken outer bevel border around the entire grid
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

        let pressed = if self.board.is_finished() || self.settings_open {
            None
        } else {
            self.viewport.pressed_cell()
        };
        let hold_progress = if self.board.is_finished() || self.settings_open {
            None
        } else {
            self.viewport.active_hold_progress(now)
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
                let is_wrong_flag = matches!(self.board.status(), GameStatus::Lost { .. })
                    && cell.state == CellState::Flagged
                    && !cell.has_mine;

                match cell.state {
                    CellState::Hidden => {
                        if pressed == Some((c, r)) {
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
                        let fill = if is_wrong_flag {
                            palette.cell_wrong_flag
                        } else {
                            palette.cell_hidden
                        };
                        icons::draw_bevel_rect(
                            &painter,
                            tile,
                            bevel_t,
                            palette.bevel_light,
                            palette.bevel_dark,
                            fill,
                            true,
                        );
                        icons::draw_flag(
                            &painter,
                            tile.center(),
                            tile.width() * 0.56,
                            palette.flag_pole,
                            palette.flag_accent,
                        );
                        if is_wrong_flag {
                            icons::draw_wrong_flag_x(
                                &painter,
                                tile.center(),
                                tile.width() * 0.65,
                                palette.loss_accent,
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
                            painter.text(
                                tile.center(),
                                Align2::CENTER_CENTER,
                                cell.adjacent_mines.to_string(),
                                FontId::monospace((tile.height() * 0.62).clamp(11.0, 30.0)),
                                palette.number_color(cell.adjacent_mines),
                            );
                        }
                    }
                }

                if let Some((hold_cell, progress)) = hold_progress
                    && hold_cell == (c, r)
                    && cell.state != CellState::Revealed
                {
                    icons::draw_progress_ring(
                        &painter,
                        tile.center(),
                        tile.width() * 0.42,
                        progress,
                        palette.flag_accent,
                    );
                }
            }
        }
    }

    fn render_ready_hint(&self, ui: &Ui, rect: Rect, palette: &ThemePalette, s: &Strings) {
        let hint_rect = Rect::from_center_size(
            Pos2::new(rect.center().x, rect.bottom() - 20.0),
            vec2((rect.width() - 24.0).min(340.0), 26.0),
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
            s.ready_hint,
            FontId::proportional(11.5),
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
        let (title, accent) = match self.board.status() {
            GameStatus::Won => {
                let secs = self.elapsed_secs();
                (
                    format!("{}  {:02}:{:02}", s.you_win, secs / 60, secs % 60),
                    palette.win_accent,
                )
            }
            GameStatus::Lost { .. } => (s.game_over.to_string(), palette.loss_accent),
            _ => return,
        };

        let banner_w = (rect.width() - 28.0).min(340.0);
        let banner_rect = Rect::from_center_size(
            Pos2::new(rect.center().x, rect.top() + 30.0),
            vec2(banner_w, 42.0),
        );
        icons::draw_bevel_rect(
            ui.painter(),
            banner_rect,
            2.5,
            palette.bevel_light,
            palette.bevel_dark,
            palette.surface,
            true,
        );

        let mut banner_ui = ui.new_child(egui::UiBuilder::new().max_rect(banner_rect.shrink(6.0)));
        banner_ui.horizontal(|ui| {
            ui.add_space(6.0);
            ui.label(RichText::new(title).strong().size(14.5).color(accent));
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                let resp = self.draw_bevel_button(ui, palette, vec2(96.0, 28.0), false, None);
                ui.painter().text(
                    resp.rect.center(),
                    Align2::CENTER_CENTER,
                    s.play_again,
                    FontId::proportional(12.5),
                    palette.text_primary,
                );
                if resp.clicked() && !self.settings_open {
                    self.reset_game(self.board.difficulty());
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

        // Full-screen dim scrim that closes the modal when tapped outside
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

        let modal_w = (screen.width() - 32.0).min(330.0);
        let modal_h = 330.0;
        let modal_rect = Rect::from_center_size(screen.center(), vec2(modal_w, modal_h));

        Area::new(Id::unique("settings_dialog"))
            .order(Order::Tooltip)
            .fixed_pos(modal_rect.min)
            .show(ctx, |ui| {
                ui.set_min_size(modal_rect.size());
                ui.set_max_size(modal_rect.size());

                icons::draw_bevel_rect(
                    ui.painter(),
                    modal_rect,
                    3.0,
                    palette.bevel_light,
                    palette.bevel_dark,
                    palette.chassis_bg,
                    true,
                );

                Frame::NONE
                    .inner_margin(Margin::same(16))
                    .show(ui, |ui| {
                        ui.vertical(|ui| {
                            // Header row
                            ui.horizontal(|ui| {
                                ui.label(
                                    RichText::new(s.settings_title)
                                        .strong()
                                        .size(17.0)
                                        .color(palette.text_primary),
                                );
                                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                    let (close_rect, close_resp) =
                                        ui.allocate_exact_size(Vec2::splat(30.0), Sense::click());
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
                                        15.0,
                                        palette.text_primary,
                                    );
                                    if close_resp.on_hover_text(s.close).clicked() {
                                        self.settings_open = false;
                                    }
                                });
                            });

                            ui.add_space(12.0);

                            // Theme section
                            ui.label(
                                RichText::new(s.theme_label)
                                    .size(13.0)
                                    .color(palette.text_muted),
                            );
                            ui.add_space(6.0);
                            ui.horizontal(|ui| {
                                ui.spacing_mut().item_spacing.x = 8.0;
                                let btn_w = ((ui.available_width() - 8.0) * 0.5).max(80.0);
                                for (mode, label) in [
                                    (ThemeMode::Dark, s.theme_dark),
                                    (ThemeMode::Light, s.theme_light),
                                ] {
                                    let selected = self.theme == mode;
                                    let (r, resp) = ui.allocate_exact_size(
                                        vec2(btn_w, 36.0),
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
                                        FontId::proportional(13.5),
                                        if selected {
                                            palette.dig_accent
                                        } else {
                                            palette.text_primary
                                        },
                                    );
                                    if resp.clicked() && !selected {
                                        self.theme = mode;
                                        self.theme.palette().apply_to_ctx(ui.ctx());
                                    }
                                }
                            });

                            ui.add_space(14.0);

                            // Language section (2-column touch-friendly grid)
                            ui.label(
                                RichText::new(s.language_label)
                                    .size(13.0)
                                    .color(palette.text_muted),
                            );
                            ui.add_space(6.0);
                            let col_w = ((ui.available_width() - 8.0) * 0.5).max(80.0);
                            for pair in Language::ALL.chunks(2) {
                                ui.horizontal(|ui| {
                                    ui.spacing_mut().item_spacing.x = 8.0;
                                    for &lang in pair {
                                        let selected = self.language == lang;
                                        let (r, resp) = ui.allocate_exact_size(
                                            vec2(col_w, 36.0),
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
                                            FontId::proportional(13.5),
                                            if selected {
                                                palette.dig_accent
                                            } else {
                                                palette.text_primary
                                            },
                                        );
                                        if resp.clicked() {
                                            self.language = lang;
                                        }
                                    }
                                });
                                ui.add_space(6.0);
                            }

                            ui.add_space(6.0);
                            ui.label(
                                RichText::new(format!("Minesweeper RS v0.1.0 • {}", s.license_label))
                                    .size(11.5)
                                    .color(palette.text_muted),
                            );
                        });
                    });
            });
    }
}

impl eframe::App for MinesweeperApp {
    fn ui(&mut self, ui: &mut Ui, _frame: &mut eframe::Frame) {
        let palette = self.theme.palette();
        let s = self.language.strings();

        if self.board.status() == GameStatus::Playing {
            ui.ctx().request_repaint_after(Duration::from_millis(200));
        }

        self.render_top_hud(ui, &palette, s);
        self.render_bottom_bar(ui, &palette, s);
        self.render_board_canvas(ui, &palette, s);
        self.render_settings_modal(ui, &palette, s);
    }
}
