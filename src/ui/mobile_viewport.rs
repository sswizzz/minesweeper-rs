#![cfg_attr(not(target_os = "android"), allow(dead_code))]

use std::ops::Range;

use egui::{PointerButton, Pos2, Rect, Response, Ui, Vec2, pos2, vec2};

/// Primary tap behavior on unrevealed cells.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InteractionMode {
    Dig,
    Flag,
}

/// Discrete board actions emitted by the gesture recognizer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BoardAction {
    TapCell(usize, usize),
    LongPressFlag(usize, usize),
    SecondaryFlag(usize, usize),
}

#[derive(Clone, Copy, Debug)]
struct PressState {
    start_pos: Pos2,
    last_pos: Pos2,
    start_time: f64,
    cell: (usize, usize),
    is_panning: bool,
    long_press_fired: bool,
    was_multi_touch: bool,
}

/// Manages camera pan/zoom and mobile-first touch gestures (tap, drag pan, long-press, pinch-zoom).
#[derive(Debug)]
pub struct BoardViewport {
    pub offset: Vec2,
    pub zoom: f32,
    pub base_cell_size: f32,
    pub needs_fit: bool,
    last_canvas_size: Vec2,
    press: Option<PressState>,
}

impl Default for BoardViewport {
    fn default() -> Self {
        Self {
            offset: Vec2::ZERO,
            zoom: 1.0,
            base_cell_size: 36.0,
            needs_fit: true,
            last_canvas_size: Vec2::ZERO,
            press: None,
        }
    }
}

impl BoardViewport {
    pub const DRAG_DEADZONE: f32 = 12.0;
    pub const LONG_PRESS_SECS: f64 = 0.35;
    pub const MIN_ZOOM: f32 = 1.0;
    pub const MAX_ZOOM: f32 = 3.0;
    const EDGE_PAD: f32 = 6.0;

    fn bottom_pad() -> f32 {
        if cfg!(target_os = "android") {
            14.0
        } else {
            6.0
        }
    }

    /// Marks the viewport to re-center and re-fit on the next frame.
    pub fn request_fit(&mut self) {
        self.needs_fit = true;
    }

    /// Current rendered cell size in logical points.
    pub fn cell_size(&self) -> f32 {
        self.base_cell_size * self.zoom
    }

    /// Fits the entire grid tightly edge-to-edge inside `rect` at default `1.0x` zoom.
    pub fn fit_to_rect(&mut self, rect: Rect, cols: usize, rows: usize) {
        if rect.width() <= 1.0 || rect.height() <= 1.0 || cols == 0 || rows == 0 {
            return;
        }

        let pad = Self::EDGE_PAD;
        let bot_pad = Self::bottom_pad();
        let avail_w = (rect.width() - pad * 2.0).max(32.0);
        let avail_h = (rect.height() - pad - bot_pad).max(32.0);

        let fit_w = avail_w / cols as f32;
        let fit_h = avail_h / rows as f32;

        self.base_cell_size = fit_w.min(fit_h).max(8.0);
        self.zoom = 1.0;

        let board_w = cols as f32 * self.base_cell_size;
        let board_h = rows as f32 * self.base_cell_size;

        let ox = (rect.width() - board_w) * 0.5;
        let oy = pad + ((rect.height() - pad - bot_pad - board_h) * 0.5).max(0.0);

        self.offset = vec2(ox, oy);
        self.needs_fit = false;
        self.last_canvas_size = rect.size();
        self.clamp_offset(rect, cols, rows);
    }

    /// Fits automatically if requested or if the canvas dimensions changed meaningfully.
    pub fn ensure_fitted(&mut self, rect: Rect, cols: usize, rows: usize) {
        let size_changed = (rect.size() - self.last_canvas_size).length_sq() > 4.0;
        if self.needs_fit || size_changed {
            self.fit_to_rect(rect, cols, rows);
        }
    }

    /// Top-left screen position of cell `(0, 0)`.
    pub fn board_origin(&self, rect: Rect, _cols: usize, _rows: usize) -> Pos2 {
        rect.min + self.offset
    }

    /// Bounding screen rectangle of the entire `cols × rows` grid.
    pub fn board_rect(&self, rect: Rect, cols: usize, rows: usize) -> Rect {
        let size = self.cell_size();
        let origin = self.board_origin(rect, cols, rows);
        Rect::from_min_size(origin, vec2(cols as f32 * size, rows as f32 * size))
    }

    /// Screen rectangle of `(col, row)`.
    pub fn cell_rect(&self, rect: Rect, cols: usize, rows: usize, col: usize, row: usize) -> Rect {
        let size = self.cell_size();
        let origin = self.board_origin(rect, cols, rows);
        let min = pos2(origin.x + col as f32 * size, origin.y + row as f32 * size);
        Rect::from_min_size(min, Vec2::splat(size))
    }

    /// Converts a screen position into grid `(col, row)`, if within the board bounds.
    pub fn screen_to_cell(
        &self,
        pos: Pos2,
        rect: Rect,
        cols: usize,
        rows: usize,
    ) -> Option<(usize, usize)> {
        if !rect.contains(pos) {
            return None;
        }
        let origin = self.board_origin(rect, cols, rows);
        let size = self.cell_size();
        if size <= 0.0 {
            return None;
        }

        let local = pos - origin;
        if local.x < 0.0 || local.y < 0.0 {
            return None;
        }

        let col = (local.x / size).floor() as usize;
        let row = (local.y / size).floor() as usize;
        if col < cols && row < rows {
            Some((col, row))
        } else {
            None
        }
    }

    /// Returns visible `(col_range, row_range)` for fast culling.
    pub fn visible_cell_range(
        &self,
        rect: Rect,
        cols: usize,
        rows: usize,
    ) -> (Range<usize>, Range<usize>) {
        let origin = self.board_origin(rect, cols, rows);
        let size = self.cell_size().max(1.0);

        let min_c = (((rect.min.x - origin.x) / size).floor() as isize).max(0) as usize;
        let max_c = (((rect.max.x - origin.x) / size).ceil() as isize).max(0) as usize;
        let min_r = (((rect.min.y - origin.y) / size).floor() as isize).max(0) as usize;
        let max_r = (((rect.max.y - origin.y) / size).ceil() as isize).max(0) as usize;

        (min_c.min(cols)..max_c.min(cols), min_r.min(rows)..max_r.min(rows))
    }

    /// Keeps the board within comfortable pan limits so it cannot be lost off-screen.
    pub fn clamp_offset(&mut self, rect: Rect, cols: usize, rows: usize) {
        let board_w = cols as f32 * self.cell_size();
        let board_h = rows as f32 * self.cell_size();
        let margin = Self::EDGE_PAD;
        let bot_pad = Self::bottom_pad();

        if board_w + margin * 2.0 <= rect.width() {
            self.offset.x = (rect.width() - board_w) * 0.5;
        } else {
            let min_x = rect.width() - board_w - margin;
            let max_x = margin;
            self.offset.x = self.offset.x.clamp(min_x, max_x);
        }

        if board_h + margin + bot_pad <= rect.height() {
            self.offset.y = margin + (rect.height() - margin - bot_pad - board_h) * 0.5;
        } else {
            let min_y = rect.height() - board_h - bot_pad;
            let max_y = margin;
            self.offset.y = self.offset.y.clamp(min_y, max_y);
        }
    }

    /// Returns the currently pressed cell (for visual press feedback) if not panning.
    pub fn pressed_cell(&self) -> Option<(usize, usize)> {
        self.press
            .filter(|p| !p.is_panning && !p.was_multi_touch)
            .map(|p| p.cell)
    }

    /// Returns `(cell, 0.0..=1.0)` while holding a finger/button toward a long-press flag.
    pub fn active_hold_progress(&self, now: f64) -> Option<((usize, usize), f32)> {
        let p = self.press?;
        if p.is_panning || p.long_press_fired || p.was_multi_touch {
            return None;
        }
        let elapsed = (now - p.start_time).max(0.0);
        // Delay visual ring slightly (80ms) so quick taps don't flash a ring.
        if elapsed < 0.08 {
            return None;
        }
        let progress = ((elapsed - 0.08) / (Self::LONG_PRESS_SECS - 0.08)).clamp(0.0, 1.0) as f32;
        Some((p.cell, progress))
    }

    /// Processes touch, mouse, pan, and pinch-to-zoom events inside the board canvas.
    pub fn handle_input(
        &mut self,
        ui: &Ui,
        response: &Response,
        rect: Rect,
        cols: usize,
        rows: usize,
    ) -> Vec<BoardAction> {
        let mut actions = Vec::new();
        let now = ui.input(|i| i.time);

        // 1. Multi-touch pinch-to-zoom & 2-finger pan (mobile).
        if let Some(mt) = ui.input(|i| i.multi_touch()) {
            if let Some(press) = &mut self.press {
                press.was_multi_touch = true;
                press.is_panning = true;
            }
            self.apply_zoom_at(mt.zoom_delta, mt.center_pos, rect, cols, rows);
            self.offset += mt.translation_delta;
            self.clamp_offset(rect, cols, rows);
            return actions;
        }

        // 2. Desktop mouse scroll wheel zoom (anchored at cursor).
        if response.hovered() {
            let (scroll_y, hover_pos) =
                ui.input(|i| (i.smooth_scroll_delta.y, i.pointer.hover_pos()));
            if scroll_y.abs() > 0.1 {
                let factor = (1.0 + scroll_y * 0.0015).clamp(0.85, 1.18);
                let anchor = hover_pos.unwrap_or_else(|| rect.center());
                self.apply_zoom_at(factor, anchor, rect, cols, rows);
            }
        }

        // 3. Desktop right-click quick flag.
        if response.secondary_clicked()
            && let Some(pos) = response.interact_pointer_pos()
            && let Some((c, r)) = self.screen_to_cell(pos, rect, cols, rows)
        {
            actions.push(BoardAction::SecondaryFlag(c, r));
        }

        // 4. Single-finger / primary pointer state machine.
        let (primary_down, primary_pressed, primary_released, interact_pos) = ui.input(|i| {
            (
                i.pointer.button_down(PointerButton::Primary),
                i.pointer.button_pressed(PointerButton::Primary),
                i.pointer.button_released(PointerButton::Primary),
                i.pointer.interact_pos(),
            )
        });

        if primary_pressed
            && let Some(pos) = interact_pos
            && rect.contains(pos)
            && let Some(cell) = self.screen_to_cell(pos, rect, cols, rows)
        {
            self.press = Some(PressState {
                start_pos: pos,
                last_pos: pos,
                start_time: now,
                cell,
                is_panning: false,
                long_press_fired: false,
                was_multi_touch: false,
            });
        }

        if primary_down && let Some(mut press) = self.press {
            if let Some(pos) = interact_pos {
                let delta_from_start = pos - press.start_pos;
                if !press.is_panning && delta_from_start.length() > Self::DRAG_DEADZONE {
                    press.is_panning = true;
                }
                if press.is_panning {
                    let frame_delta = pos - press.last_pos;
                    self.offset += frame_delta;
                    self.clamp_offset(rect, cols, rows);
                }
                press.last_pos = pos;
            }

            if !press.is_panning && !press.long_press_fired && !press.was_multi_touch {
                let elapsed = now - press.start_time;
                if elapsed >= Self::LONG_PRESS_SECS {
                    press.long_press_fired = true;
                    actions.push(BoardAction::LongPressFlag(press.cell.0, press.cell.1));
                } else {
                    // Keep animating the long-press hold ring smoothly.
                    ui.ctx().request_repaint();
                }
            }

            self.press = Some(press);
        }

        if primary_released {
            if let Some(press) = self.press.take()
                && !press.is_panning
                && !press.long_press_fired
                && !press.was_multi_touch
            {
                let release_cell = interact_pos
                    .and_then(|pos| self.screen_to_cell(pos, rect, cols, rows))
                    .unwrap_or(press.cell);
                actions.push(BoardAction::TapCell(release_cell.0, release_cell.1));
            } else {
                self.press = None;
            }
        } else if !primary_down {
            self.press = None;
        }

        actions
    }

    fn apply_zoom_at(
        &mut self,
        factor: f32,
        anchor: Pos2,
        rect: Rect,
        cols: usize,
        rows: usize,
    ) {
        if !factor.is_finite() || (factor - 1.0).abs() < 1e-4 {
            return;
        }
        let old_zoom = self.zoom;
        let new_zoom = (old_zoom * factor).clamp(Self::MIN_ZOOM, Self::MAX_ZOOM);
        if (new_zoom - old_zoom).abs() < 1e-4 {
            return;
        }

        let ratio = new_zoom / old_zoom;
        let local_anchor = anchor - rect.min;
        self.offset = local_anchor - (local_anchor - self.offset) * ratio;
        self.zoom = new_zoom;
        self.clamp_offset(rect, cols, rows);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn screen_to_cell_and_cell_rect_round_trip() {
        let mut vp = BoardViewport::default();
        let rect = Rect::from_min_size(pos2(0.0, 100.0), vec2(400.0, 600.0));
        vp.fit_to_rect(rect, 9, 9);

        let cell_r = vp.cell_rect(rect, 9, 9, 3, 5);
        assert_eq!(vp.screen_to_cell(cell_r.center(), rect, 9, 9), Some((3, 5)));
        assert_eq!(vp.screen_to_cell(pos2(10.0, 20.0), rect, 9, 9), None);
    }

    #[test]
    fn visible_cell_range_culls_offscreen_tiles() {
        let mut vp = BoardViewport::default();
        let rect = Rect::from_min_size(pos2(0.0, 0.0), vec2(200.0, 200.0));
        vp.base_cell_size = 50.0;
        vp.zoom = 1.0;
        vp.offset = vec2(-100.0, -150.0);

        let (cols_range, rows_range) = vp.visible_cell_range(rect, 16, 30);
        assert_eq!(cols_range, 2..6);
        assert_eq!(rows_range, 3..7);
    }

    #[test]
    fn clamp_offset_keeps_large_board_within_bounds() {
        let mut vp = BoardViewport::default();
        let rect = Rect::from_min_size(pos2(0.0, 0.0), vec2(380.0, 600.0));
        vp.base_cell_size = 40.0;
        vp.zoom = 1.0;
        vp.offset = vec2(500.0, -5000.0);
        vp.clamp_offset(rect, 16, 30);

        assert!(vp.offset.x <= BoardViewport::EDGE_PAD);
        assert!(vp.offset.y >= rect.height() - (30.0 * 40.0) - BoardViewport::bottom_pad());
    }

    #[test]
    fn fit_to_rect_fits_hard_grid_edge_to_edge_at_default_zoom() {
        let mut vp = BoardViewport::default();
        let rect = Rect::from_min_size(pos2(0.0, 0.0), vec2(400.0, 760.0));
        vp.fit_to_rect(rect, 16, 30);

        assert_eq!(vp.zoom, 1.0);
        let board = vp.board_rect(rect, 16, 30);
        assert!(board.width() <= rect.width() + 0.1);
        assert!(board.height() <= rect.height() + 0.1);
    }
}
