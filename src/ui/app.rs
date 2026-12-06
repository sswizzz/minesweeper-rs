use std::time::{Duration, Instant};

use egui::{
    Align, Align2, Color32, CornerRadius, FontId, Frame, Layout, Margin, Panel, Rect, RichText,
    Sense, Stroke, StrokeKind, Ui, Vec2, vec2,
};

use crate::game::{Board, CellState, Difficulty, GameStatus, RevealOutcome};

use super::icons;
use super::theme::{ThemeMode, ThemePalette};
use super::viewport::{BoardAction, BoardViewport, InteractionMode};

/// Main Minesweeper application implementing `eframe::App` (egui 0.38+).
pub struct MinesweeperApp {
    board: Board,
    theme: ThemeMode,
    mode: InteractionMode,
    viewport: BoardViewport,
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
            mode: InteractionMode::Dig,
            viewport: BoardViewport::default(),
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

    fn render_top_hud(&mut self, ui: &mut Ui, palette: &ThemePalette) {
        let top_inset = if cfg!(target_os = "android") { 28.0 } else { 8.0 };

        Panel::top("top_hud")
            .show_separator_line(false)
            .frame(
                Frame::NONE
                    .fill(palette.surface)
                    .inner_margin(Margin {
                        left: 14,
                        right: 14,
                        top: top_inset as i8,
                        bottom: 10,
                    })
                    .stroke(Stroke::new(1.0, palette.border)),
            )
            .show(ui, |ui| {
                ui.vertical(|ui| {
                    ui.horizontal(|ui| {
                        // Left: Mine counter pill
                        self.draw_stat_pill(ui, palette, true, &format!("{}", self.board.remaining_mines()));
                        ui.add_space(6.0);
                        // Timer pill
                        let secs = self.elapsed_secs();
                        let time_str = format!("{:02}:{:02}", secs / 60, secs % 60);
                        self.draw_stat_pill(ui, palette, false, &time_str);

                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            // Theme toggle button
                            if self.draw_icon_button(ui, palette, 38.0, "Toggle theme", |painter, center| {
                                icons::draw_theme_icon(
                                    painter,
                                    center,
                                    18.0,
                                    self.theme,
                                    palette.text_primary,
                                    palette.surface_elevated,
                                );
                            }) {
                                self.theme.toggle();
                                self.theme.palette().apply_to_ctx(ui.ctx());
                            }

                            ui.add_space(6.0);

                            // Reset button
                            if self.draw_icon_button(ui, palette, 38.0, "New game", |painter, center| {
                                icons::draw_reset_icon(painter, center, 18.0, palette.text_primary);
                            }) {
                                self.reset_game(self.board.difficulty());
                            }
                        });
                    });

                    ui.add_space(10.0);

                    // Difficulty segmented selector
                    self.render_difficulty_tabs(ui, palette);
                });
            });
    }

    fn draw_stat_pill(&self, ui: &mut Ui, palette: &ThemePalette, is_mine: bool, label: &str) {
        Frame::NONE
            .fill(palette.surface_elevated)
            .corner_radius(CornerRadius::same(12))
            .inner_margin(Margin::symmetric(10, 6))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 6.0;
                    let (icon_rect, _) = ui.allocate_exact_size(Vec2::splat(16.0), Sense::hover());
                    if is_mine {
                        icons::draw_mine(
                            ui.painter(),
                            icon_rect.center(),
                            7.5,
                            palette.flag_accent,
                            palette.surface_elevated,
                        );
                    } else {
                        let c = icon_rect.center();
                        let stroke = Stroke::new(1.6, palette.dig_accent);
                        ui.painter().circle_stroke(c, 6.5, stroke);
                        ui.painter()
                            .line_segment([c, c + vec2(0.0, -3.8)], stroke);
                        ui.painter()
                            .line_segment([c, c + vec2(3.0, 1.0)], stroke);
                    }
                    ui.label(
                        RichText::new(label)
                            .font(FontId::monospace(15.0))
                            .strong()
                            .color(palette.text_primary),
                    );
                });
            });
    }

    fn draw_icon_button(
        &self,
        ui: &mut Ui,
        palette: &ThemePalette,
        size: f32,
        tooltip: &str,
        draw_fn: impl FnOnce(&egui::Painter, egui::Pos2),
    ) -> bool {
        let (rect, response) = ui.allocate_exact_size(Vec2::splat(size), Sense::click());
        let bg = if response.is_pointer_button_down_on() {
            palette.cell_hidden_pressed
        } else if response.hovered() {
            palette.cell_hidden_highlight
        } else {
            palette.surface_elevated
        };
        ui.painter()
            .rect_filled(rect, CornerRadius::same(11), bg);
        draw_fn(ui.painter(), rect.center());
        response.on_hover_text(tooltip).clicked()
    }

    fn render_difficulty_tabs(&mut self, ui: &mut Ui, palette: &ThemePalette) {
        let current = self.board.difficulty();
        let avail = ui.available_width();
        let gap = 6.0;
        let tab_w = ((avail - gap * 2.0) / 3.0).max(60.0);

        Frame::NONE
            .fill(palette.bg)
            .corner_radius(CornerRadius::same(12))
            .inner_margin(Margin::same(3))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = gap;
                    for diff in Difficulty::ALL {
                        let selected = diff == current;
                        let (rect, resp) =
                            ui.allocate_exact_size(vec2(tab_w - 2.0, 32.0), Sense::click());
                        let fill = if selected {
                            palette.dig_accent
                        } else if resp.hovered() {
                            palette.surface_elevated
                        } else {
                            Color32::TRANSPARENT
                        };
                        ui.painter()
                            .rect_filled(rect, CornerRadius::same(9), fill);

                        let text_color = if selected {
                            Color32::WHITE
                        } else {
                            palette.text_muted
                        };
                        let text = format!("{}  {}", diff.label(), diff.short_dims());
                        ui.painter().text(
                            rect.center(),
                            Align2::CENTER_CENTER,
                            text,
                            FontId::proportional(12.5),
                            text_color,
                        );

                        if resp.clicked() && !selected {
                            self.reset_game(diff);
                        }
                    }
                });
            });
    }

    fn render_bottom_bar(&mut self, ui: &mut Ui, palette: &ThemePalette) {
        let bottom_inset = if cfg!(target_os = "android") { 18.0 } else { 10.0 };

        Panel::bottom("bottom_bar")
            .show_separator_line(false)
            .frame(
                Frame::NONE
                    .fill(palette.surface)
                    .inner_margin(Margin {
                        left: 14,
                        right: 14,
                        top: 10,
                        bottom: bottom_inset as i8,
                    })
                    .stroke(Stroke::new(1.0, palette.border)),
            )
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 10.0;
                    let total_w = ui.available_width();
                    let fit_w = 82.0;
                    let toggle_w = ((total_w - fit_w - 20.0) * 0.5).max(88.0);
                    let btn_h = 46.0;

                    // Dig button
                    if self.draw_mode_button(
                        ui,
                        palette,
                        vec2(toggle_w, btn_h),
                        self.mode == InteractionMode::Dig,
                        palette.dig_accent,
                        "Dig",
                        |painter, center, color| {
                            icons::draw_dig_icon(painter, center, 18.0, color);
                        },
                    ) {
                        self.mode = InteractionMode::Dig;
                    }

                    // Flag button
                    if self.draw_mode_button(
                        ui,
                        palette,
                        vec2(toggle_w, btn_h),
                        self.mode == InteractionMode::Flag,
                        palette.flag_accent,
                        "Flag",
                        |painter, center, color| {
                            icons::draw_flag(painter, center, 18.0, color, color);
                        },
                    ) {
                        self.mode = InteractionMode::Flag;
                    }

                    // Fit / Zoom reset button
                    let (fit_rect, fit_resp) =
                        ui.allocate_exact_size(vec2(fit_w, btn_h), Sense::click());
                    let fit_bg = if fit_resp.is_pointer_button_down_on() {
                        palette.cell_hidden_pressed
                    } else if fit_resp.hovered() {
                        palette.cell_hidden_highlight
                    } else {
                        palette.surface_elevated
                    };
                    ui.painter()
                        .rect_filled(fit_rect, CornerRadius::same(14), fit_bg);
                    let icon_center = fit_rect.center() - vec2(18.0, 0.0);
                    icons::draw_fit_icon(ui.painter(), icon_center, 16.0, palette.text_primary);
                    let zoom_pct = (self.viewport.zoom * 100.0).round() as u32;
                    ui.painter().text(
                        fit_rect.center() + vec2(12.0, 0.0),
                        Align2::CENTER_CENTER,
                        format!("{zoom_pct}%"),
                        FontId::proportional(13.0),
                        palette.text_primary,
                    );
                    if fit_resp.on_hover_text("Center & reset zoom").clicked() {
                        self.viewport.request_fit();
                    }
                });
            });
    }

    #[expect(clippy::too_many_arguments)]
    fn draw_mode_button(
        &self,
        ui: &mut Ui,
        palette: &ThemePalette,
        size: Vec2,
        active: bool,
        accent: Color32,
        label: &str,
        draw_icon: impl FnOnce(&egui::Painter, egui::Pos2, Color32),
    ) -> bool {
        let (rect, resp) = ui.allocate_exact_size(size, Sense::click());
        let bg = if active {
            accent
        } else if resp.hovered() {
            palette.cell_hidden_highlight
        } else {
            palette.surface_elevated
        };
        let fg = if active {
            Color32::WHITE
        } else {
            palette.text_primary
        };

        ui.painter().rect_filled(rect, CornerRadius::same(14), bg);
        if !active {
            ui.painter().rect_stroke(
                rect,
                CornerRadius::same(14),
                Stroke::new(1.0, palette.border),
                StrokeKind::Inside,
            );
        }

        draw_icon(ui.painter(), rect.center() - vec2(20.0, 0.0), fg);
        ui.painter().text(
            rect.center() + vec2(12.0, 0.0),
            Align2::CENTER_CENTER,
            label,
            FontId::proportional(15.0),
            fg,
        );

        resp.clicked()
    }

    fn render_board_canvas(&mut self, ui: &mut Ui, palette: &ThemePalette) {
        egui::CentralPanel::default()
            .frame(Frame::NONE.fill(palette.bg))
            .show(ui, |ui| {
                let avail = ui.available_size();
                let (rect, response) = ui.allocate_exact_size(avail, Sense::click_and_drag());
                let cols = self.board.cols();
                let rows = self.board.rows();

                self.viewport.ensure_fitted(rect, cols, rows);

                let now = ui.input(|i| i.time);
                let actions = self.viewport.handle_input(ui, &response, rect, cols, rows);
                for action in actions {
                    self.handle_board_action(action, now);
                }

                // Clear expired chord-mismatch highlight.
                if let Some((_, ts)) = self.chord_hint {
                    if now - ts > 0.25 {
                        self.chord_hint = None;
                    } else {
                        ui.ctx().request_repaint();
                    }
                }

                self.paint_board(ui, rect, palette, now);

                if self.board.is_finished() {
                    self.render_status_banner(ui, rect, palette);
                } else if self.board.status() == GameStatus::Ready {
                    self.render_ready_hint(ui, rect, palette);
                }
            });
    }

    fn paint_board(&self, ui: &Ui, rect: Rect, palette: &ThemePalette, now: f64) {
        let painter = ui.painter_at(rect);
        let cols = self.board.cols();
        let rows = self.board.rows();
        let cell_size = self.viewport.cell_size();
        let gap = (cell_size * 0.075).clamp(1.5, 3.5);
        let radius = CornerRadius::same((cell_size * 0.18).clamp(3.0, 8.0) as u8);

        let pressed = if self.board.is_finished() {
            None
        } else {
            self.viewport.pressed_cell()
        };
        let hold_progress = if self.board.is_finished() {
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
                let tile = self
                    .viewport
                    .cell_rect(rect, cols, rows, c, r)
                    .shrink(gap * 0.5);

                let is_detonated = matches!(
                    self.board.status(),
                    GameStatus::Lost { detonated } if detonated == (c, r)
                );
                let is_wrong_flag = matches!(self.board.status(), GameStatus::Lost { .. })
                    && cell.state == CellState::Flagged
                    && !cell.has_mine;

                match cell.state {
                    CellState::Hidden => {
                        let is_pressed = pressed == Some((c, r));
                        let fill = if is_pressed {
                            palette.cell_hidden_pressed
                        } else {
                            palette.cell_hidden
                        };
                        painter.rect_filled(tile, radius, fill);
                        if !is_pressed {
                            painter.rect_stroke(
                                tile,
                                radius,
                                Stroke::new(1.0, palette.cell_hidden_highlight),
                                StrokeKind::Inside,
                            );
                        }
                    }
                    CellState::Flagged => {
                        let fill = if is_wrong_flag {
                            palette.cell_wrong_flag
                        } else {
                            palette.cell_hidden
                        };
                        painter.rect_filled(tile, radius, fill);
                        painter.rect_stroke(
                            tile,
                            radius,
                            Stroke::new(1.0, palette.cell_hidden_highlight),
                            StrokeKind::Inside,
                        );
                        icons::draw_flag(
                            &painter,
                            tile.center(),
                            tile.width() * 0.58,
                            palette.text_primary,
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
                        painter.rect_filled(tile, radius, fill);
                        let border_color = if chord_hint_cell == Some((c, r)) {
                            palette.flag_accent
                        } else {
                            palette.cell_revealed_border
                        };
                        painter.rect_stroke(
                            tile,
                            radius,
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
                                FontId::proportional((tile.height() * 0.56).clamp(11.0, 28.0)),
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

    fn render_ready_hint(&self, ui: &Ui, rect: Rect, palette: &ThemePalette) {
        let hint_rect = Rect::from_center_size(
            egui::pos2(rect.center().x, rect.bottom() - 22.0),
            vec2((rect.width() - 28.0).min(320.0), 28.0),
        );
        ui.painter().rect_filled(
            hint_rect,
            CornerRadius::same(14),
            palette.surface.gamma_multiply(0.92),
        );
        ui.painter().text(
            hint_rect.center(),
            Align2::CENTER_CENTER,
            "Tap to start • Hold to flag • Pinch to zoom",
            FontId::proportional(11.5),
            palette.text_muted,
        );
    }

    fn render_status_banner(&mut self, ui: &mut Ui, rect: Rect, palette: &ThemePalette) {
        let (title, accent) = match self.board.status() {
            GameStatus::Won => {
                let secs = self.elapsed_secs();
                (
                    format!("You Win!  {:02}:{:02}", secs / 60, secs % 60),
                    palette.win_accent,
                )
            }
            GameStatus::Lost { .. } => ("Game Over".to_string(), palette.loss_accent),
            _ => return,
        };

        let banner_w = (rect.width() - 32.0).min(340.0);
        let banner_rect = Rect::from_center_size(
            egui::pos2(rect.center().x, rect.top() + 34.0),
            vec2(banner_w, 46.0),
        );

        let mut banner_ui = ui.new_child(egui::UiBuilder::new().max_rect(banner_rect));
        Frame::NONE
            .fill(palette.surface.gamma_multiply(0.96))
            .corner_radius(CornerRadius::same(16))
            .stroke(Stroke::new(1.5, accent))
            .inner_margin(Margin::symmetric(14, 8))
            .show(&mut banner_ui, |ui| {
                ui.horizontal(|ui| {
                    ui.label(RichText::new(title).strong().size(15.0).color(accent));
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        let (btn_rect, btn_resp) =
                            ui.allocate_exact_size(vec2(96.0, 30.0), Sense::click());
                        let btn_bg = if btn_resp.hovered() {
                            accent.gamma_multiply(0.85)
                        } else {
                            accent
                        };
                        ui.painter()
                            .rect_filled(btn_rect, CornerRadius::same(10), btn_bg);
                        ui.painter().text(
                            btn_rect.center(),
                            Align2::CENTER_CENTER,
                            "Play Again",
                            FontId::proportional(13.0),
                            Color32::WHITE,
                        );
                        if btn_resp.clicked() {
                            self.reset_game(self.board.difficulty());
                        }
                    });
                });
            });
    }
}

impl eframe::App for MinesweeperApp {
    fn ui(&mut self, ui: &mut Ui, _frame: &mut eframe::Frame) {
        let palette = self.theme.palette();

        if self.board.status() == GameStatus::Playing {
            ui.ctx()
                .request_repaint_after(Duration::from_millis(200));
        }

        self.render_top_hud(ui, &palette);
        self.render_bottom_bar(ui, &palette);
        self.render_board_canvas(ui, &palette);
    }
}
