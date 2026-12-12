use std::sync::Arc;
use std::time::{Duration, Instant};

use egui::{
    Align, Align2, Area, Color32, FontData, FontDefinitions, FontFamily, FontId, Frame, Id,
    Layout, Margin, Order, Panel, Pos2, Rect, RichText, ScrollArea, Sense, Shape, Stroke,
    StrokeKind, Ui, Vec2, vec2,
};

use crate::game::{Board, CellState, Difficulty, GameStatus, RevealOutcome};

use super::i18n::{Language, Strings};
use super::icons::{self, SmileyMood};
use super::theme::{ThemeMode, ThemePalette};
use super::mobile_viewport::{BoardAction, BoardViewport, InteractionMode};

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
    banner_dismissed: bool,
}

impl MinesweeperApp {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        Self::install_fonts(&cc.egui_ctx);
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
            banner_dismissed: false,
        }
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

    fn reset_game(&mut self, difficulty: Difficulty) {
        self.board.reset(difficulty);
        self.started_at = None;
        self.finished_elapsed = None;
        self.chord_hint = None;
        self.banner_dismissed = false;
        self.viewport.request_fit();
    }

    fn replay_game(&mut self) {
        if self.board.restart_same_board() {
            self.started_at = None;
            self.finished_elapsed = None;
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
        let top_inset = if cfg!(target_os = "android") { 36.0 } else { 8.0 };

        Panel::top("top_hud")
            .show_separator_line(false)
            .frame(
                Frame::NONE
                    .fill(palette.chassis_bg)
                    .inner_margin(Margin {
                        left: 6,
                        right: 6,
                        top: top_inset as i8,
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
        let show_replay = self.board.can_replay();

        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 4.0;
            let icon_btn_size = 32.0;
            let mut right_count = 2.0;
            if show_fit {
                right_count += 1.0;
            }
            if show_replay {
                right_count += 1.0;
            }
            let right_reserved = icon_btn_size * right_count + 4.0 * right_count + 4.0;
            let tab_w = ((ui.available_width() - right_reserved - 8.0) / 3.0).max(46.0);

            for diff in Difficulty::PRESETS {
                let selected = diff == current;
                let fill = if selected {
                    Some(palette.cell_revealed)
                } else {
                    None
                };
                let resp =
                    self.draw_bevel_button(ui, palette, vec2(tab_w, 30.0), selected, fill);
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
                    FontId::proportional(12.5),
                    text_color,
                );
                if resp.clicked() && !selected && !self.settings_open {
                    self.reset_game(diff);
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
                    17.0,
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
                    17.0,
                    self.theme,
                    palette.text_primary,
                    palette.surface,
                );
                if theme_resp.on_hover_text(s.tooltip_theme).clicked() && !self.settings_open {
                    self.theme.toggle();
                    self.theme.palette().apply_to_ctx(ui.ctx());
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
                        16.0,
                        palette.dig_accent,
                    );
                    if fit_resp.on_hover_text(s.tooltip_fit).clicked() && !self.settings_open {
                        self.viewport.request_fit();
                    }
                }

                // Compact Replay same board button
                if show_replay {
                    let replay_resp = self.draw_bevel_button(
                        ui,
                        palette,
                        Vec2::splat(icon_btn_size),
                        false,
                        None,
                    );
                    icons::draw_replay_icon(
                        ui.painter(),
                        replay_resp.rect.center(),
                        16.0,
                        palette.text_primary,
                    );
                    if replay_resp.on_hover_text(s.tooltip_replay_board).clicked()
                        && !self.settings_open
                    {
                        self.replay_game();
                    }
                }
            });
        });
    }

    fn render_classic_status_bar(&mut self, ui: &mut Ui, palette: &ThemePalette, s: &Strings) {
        let bar_w = ui.available_width();
        let bar_h = 52.0;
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

        let inner = bar_rect.shrink(7.0);
        let led_size = vec2(62.0, 34.0);
        let btn_size = 38.0;
        let center_gap = 6.0;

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

        // Center cluster: [Mine (Dig)] [Smiley (Reset)] [Flag]
        let center = inner.center();
        let step = btn_size + center_gap;

        // Left of smiley: Mine icon button (Dig mode)
        let dig_rect = Rect::from_center_size(
            Pos2::new(center.x - step, center.y),
            Vec2::splat(btn_size),
        );
        let dig_resp = ui.interact(dig_rect, Id::unique("mode_dig"), Sense::click());
        let dig_active = self.mode == InteractionMode::Dig;
        let dig_down = dig_active || (!self.settings_open && dig_resp.is_pointer_button_down_on());
        let dig_fill = if dig_active {
            palette.cell_revealed
        } else {
            palette.surface
        };
        icons::draw_bevel_rect(
            ui.painter(),
            dig_rect,
            2.5,
            palette.bevel_light,
            palette.bevel_dark,
            dig_fill,
            !dig_down,
        );
        if dig_active {
            ui.painter().rect_filled(
                Rect::from_min_max(
                    Pos2::new(dig_rect.min.x + 4.0, dig_rect.max.y - 4.5),
                    Pos2::new(dig_rect.max.x - 4.0, dig_rect.max.y - 2.5),
                ),
                0.0,
                palette.dig_accent,
            );
        }
        icons::draw_mine(
            ui.painter(),
            dig_rect.center(),
            10.5,
            palette.mine_body,
            dig_fill,
        );
        if dig_resp.on_hover_text(s.dig).clicked() && !self.settings_open {
            self.mode = InteractionMode::Dig;
        }

        // Center: Reactive 3D bevel smiley reset button
        let smiley_rect = Rect::from_center_size(center, Vec2::splat(btn_size));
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

        // Right of smiley: Red Flag icon button (Flag mode)
        let flag_rect = Rect::from_center_size(
            Pos2::new(center.x + step, center.y),
            Vec2::splat(btn_size),
        );
        let flag_resp = ui.interact(flag_rect, Id::unique("mode_flag"), Sense::click());
        let flag_active = self.mode == InteractionMode::Flag;
        let flag_down = flag_active || (!self.settings_open && flag_resp.is_pointer_button_down_on());
        let flag_fill = if flag_active {
            palette.cell_revealed
        } else {
            palette.surface
        };
        icons::draw_bevel_rect(
            ui.painter(),
            flag_rect,
            2.5,
            palette.bevel_light,
            palette.bevel_dark,
            flag_fill,
            !flag_down,
        );
        if flag_active {
            ui.painter().rect_filled(
                Rect::from_min_max(
                    Pos2::new(flag_rect.min.x + 4.0, flag_rect.max.y - 4.5),
                    Pos2::new(flag_rect.max.x - 4.0, flag_rect.max.y - 2.5),
                ),
                0.0,
                palette.flag_accent,
            );
        }
        icons::draw_flag(
            ui.painter(),
            flag_rect.center(),
            20.0,
            palette.flag_pole,
            palette.flag_accent,
        );
        if flag_resp.on_hover_text(s.flag).clicked() && !self.settings_open {
            self.mode = InteractionMode::Flag;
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

                if self.board.status() == GameStatus::Won {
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
            Pos2::new(rect.center().x, rect.bottom() - 24.0),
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
            s.ready_hint_mobile,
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
        if self.banner_dismissed || self.board.status() != GameStatus::Won {
            return;
        }

        let secs = self.elapsed_secs();
        let title = format!("{}  {:02}:{:02}", s.you_win, secs / 60, secs % 60);

        let banner_w = (rect.width() - 24.0).min(340.0);
        let banner_rect = Rect::from_center_size(
            Pos2::new(rect.center().x, rect.bottom() - 24.0),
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
            Pos2::new(banner_rect.min.x + 12.0, banner_rect.center().y),
            Align2::LEFT_CENTER,
            title,
            FontId::proportional(13.0),
            palette.win_accent,
        );
        ui.painter().text(
            Pos2::new(banner_rect.max.x - 12.0, banner_rect.center().y),
            Align2::RIGHT_CENTER,
            "×",
            FontId::proportional(14.0),
            palette.text_muted,
        );
        if dismiss_resp.clicked() && !self.settings_open {
            self.banner_dismissed = true;
        }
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

        let modal_w = (screen.width() - 32.0).min(336.0);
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
                                            .size(17.0)
                                            .color(palette.text_primary),
                                    );
                                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                        let (close_rect, close_resp) = ui.allocate_exact_size(
                                            Vec2::splat(30.0),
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
                                    ui.spacing_mut().item_spacing.x = 6.0;
                                    let btn_w = ((inner_w - 12.0) / 3.0).max(60.0);
                                    for (mode, label) in [
                                        (ThemeMode::Dark, s.theme_dark),
                                        (ThemeMode::Oled, s.theme_oled),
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
                                            FontId::proportional(13.0),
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
                                let col_w = ((inner_w - 8.0) * 0.5).max(80.0);
                                let lang_pairs: Vec<_> = Language::ALL.chunks(2).collect();
                                let lang_row_count = lang_pairs.len();
                                for (row_idx, pair) in lang_pairs.into_iter().enumerate() {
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
                                    if row_idx + 1 < lang_row_count {
                                        ui.add_space(6.0);
                                    }
                                }

                                ui.add_space(12.0);
                                ui.label(
                                    RichText::new(format!(
                                        "Minesweeper RS v{} • {}",
                                        env!("CARGO_PKG_VERSION"),
                                        s.license_label
                                    ))
                                    .size(11.5)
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
        self.theme.palette().chassis_bg.to_normalized_gamma_f32()
    }

    fn ui(&mut self, ui: &mut Ui, _frame: &mut eframe::Frame) {
        let palette = self.theme.palette();
        let s = self.language.strings();

        if self.board.status() == GameStatus::Playing {
            ui.ctx().request_repaint_after(Duration::from_millis(200));
        }

        self.render_top_hud(ui, &palette, s);
        self.render_board_canvas(ui, &palette, s);
        self.render_settings_modal(ui, &palette, s);
    }
}
