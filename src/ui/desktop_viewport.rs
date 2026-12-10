use std::ops::Range;

use egui::{PointerButton, Pos2, Rect, Response, Ui, Vec2, pos2, vec2};

/// Discrete board actions emitted by the desktop mouse input handler.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BoardAction {
    RevealCell(usize, usize),
    ToggleFlag(usize, usize),
    ChordCell(usize, usize),
}

/// Manages desktop viewport camera (auto-fit, scroll zoom, drag pan) and classic PC mouse chording.
#[derive(Debug)]
pub struct BoardViewport {
    pub offset: Vec2,
    pub zoom: f32,
    pub base_cell_size: f32,
    pub needs_fit: bool,
    last_canvas_size: Vec2,
    pressed_cell: Option<(usize, usize)>,
    chord_preview_cell: Option<(usize, usize)>,
    left_down: bool,
    left_start_pos: Option<Pos2>,
    left_last_pos: Option<Pos2>,
    is_panning: bool,
    chord_was_active: bool,
    suppress_left_release: bool,
}

impl Default for BoardViewport {
    fn default() -> Self {
        Self {
            offset: Vec2::ZERO,
            zoom: 1.0,
            base_cell_size: 32.0,
            needs_fit: true,
            last_canvas_size: Vec2::ZERO,
            pressed_cell: None,
            chord_preview_cell: None,
            left_down: false,
            left_start_pos: None,
            left_last_pos: None,
            is_panning: false,
            chord_was_active: false,
            suppress_left_release: false,
        }
    }
}

impl BoardViewport {
    pub const DRAG_DEADZONE: f32 = 10.0;
    pub const MIN_ZOOM: f32 = 1.0;
    pub const MAX_ZOOM: f32 = 2.5;
    const EDGE_PAD: f32 = 8.0;

    /// Marks the viewport to re-center and re-fit on the next frame.
    pub fn request_fit(&mut self) {
        self.needs_fit = true;
    }

    /// Current rendered cell size in logical points.
    pub fn cell_size(&self) -> f32 {
        self.base_cell_size * self.zoom
    }

    /// Fits the entire grid neatly inside `rect` at default `1.0x` zoom.
    pub fn fit_to_rect(&mut self, rect: Rect, cols: usize, rows: usize) {
        if rect.width() <= 1.0 || rect.height() <= 1.0 || cols == 0 || rows == 0 {
            return;
        }

        let pad = Self::EDGE_PAD;
        let avail_w = (rect.width() - pad * 2.0).max(32.0);
        let avail_h = (rect.height() - pad * 2.0).max(32.0);

        let fit_w = avail_w / cols as f32;
        let fit_h = avail_h / rows as f32;

        self.base_cell_size = fit_w.min(fit_h).max(12.0);
        self.zoom = 1.0;

        let board_w = cols as f32 * self.base_cell_size;
        let board_h = rows as f32 * self.base_cell_size;

        let ox = (rect.width() - board_w) * 0.5;
        let oy = pad + ((rect.height() - pad * 2.0 - board_h) * 0.5).max(0.0);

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

    /// Returns visible `(col_range, row_range)` for viewport culling.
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

        if board_w + margin * 2.0 <= rect.width() {
            self.offset.x = (rect.width() - board_w) * 0.5;
        } else {
            let min_x = rect.width() - board_w - margin;
            let max_x = margin;
            self.offset.x = self.offset.x.clamp(min_x, max_x);
        }

        if board_h + margin * 2.0 <= rect.height() {
            self.offset.y = (rect.height() - board_h) * 0.5;
        } else {
            let min_y = rect.height() - board_h - margin;
            let max_y = margin;
            self.offset.y = self.offset.y.clamp(min_y, max_y);
        }
    }

    /// Single hidden cell currently pressed with the left mouse button.
    pub const fn pressed_cell(&self) -> Option<(usize, usize)> {
        if self.is_panning || self.chord_preview_cell.is_some() {
            None
        } else {
            self.pressed_cell
        }
    }

    /// Center cell whose 3x3 neighborhood is currently depressed during Middle or Left+Right chord hold.
    pub const fn chord_preview_cell(&self) -> Option<(usize, usize)> {
        self.chord_preview_cell
    }

    /// Processes classic PC mouse actions (left reveal, right instant flag, middle/L+R chord, scroll zoom).
    pub fn handle_input(
        &mut self,
        ui: &Ui,
        response: &Response,
        rect: Rect,
        cols: usize,
        rows: usize,
    ) -> Vec<BoardAction> {
        let mut actions = Vec::new();

        // 1. Scroll wheel zoom anchored at cursor.
        if response.hovered() {
            let (scroll_y, hover_pos) =
                ui.input(|i| (i.smooth_scroll_delta.y, i.pointer.hover_pos()));
            if scroll_y.abs() > 0.1 {
                let factor = (1.0 + scroll_y * 0.0015).clamp(0.85, 1.18);
                let anchor = hover_pos.unwrap_or_else(|| rect.center());
                self.apply_zoom_at(factor, anchor, rect, cols, rows);
            }
        }

        let (
            left_down,
            left_pressed,
            left_released,
            right_down,
            right_pressed,
            middle_down,
            hover_pos,
            interact_pos,
        ) = ui.input(|i| {
            (
                i.pointer.button_down(PointerButton::Primary),
                i.pointer.button_pressed(PointerButton::Primary),
                i.pointer.button_released(PointerButton::Primary),
                i.pointer.button_down(PointerButton::Secondary),
                i.pointer.button_pressed(PointerButton::Secondary),
                i.pointer.button_down(PointerButton::Middle),
                i.pointer.hover_pos(),
                i.pointer.interact_pos(),
            )
        });

        let pointer_pos = hover_pos.or(interact_pos);
        let hovered_cell = pointer_pos.and_then(|pos| self.screen_to_cell(pos, rect, cols, rows));

        // 2. Classic Middle-button or simultaneous Left+Right chord hold.
        let chord_hold_now =
            middle_down || (left_down && right_down && (self.left_down || self.chord_was_active));

        if chord_hold_now {
            self.chord_was_active = true;
            self.suppress_left_release = true;
            self.pressed_cell = None;
            self.chord_preview_cell = hovered_cell;
        } else if self.chord_was_active {
            if let Some((c, r)) = self.chord_preview_cell.take().or(hovered_cell) {
                actions.push(BoardAction::ChordCell(c, r));
            }
            self.chord_was_active = false;
        }

        // 3. Instant Right-click flag when not chording with Left button.
        if right_pressed
            && !left_down
            && !self.chord_was_active
            && let Some(pos) = pointer_pos
            && let Some((c, r)) = self.screen_to_cell(pos, rect, cols, rows)
        {
            actions.push(BoardAction::ToggleFlag(c, r));
        }

        // 4. Left button single-cell press, optional zoomed drag-pan, and release reveal.
        if left_pressed && let Some(pos) = pointer_pos && rect.contains(pos) {
            self.left_down = true;
            self.left_start_pos = Some(pos);
            self.left_last_pos = Some(pos);
            self.is_panning = false;
            self.suppress_left_release = right_down;
            self.pressed_cell = if right_down { None } else { hovered_cell };
        }

        if self.left_down
            && left_down
            && !chord_hold_now
            && let Some(pos) = pointer_pos
        {
            if self.zoom > 1.01
                && let Some(start) = self.left_start_pos
                && !self.is_panning
                && (pos - start).length() > Self::DRAG_DEADZONE
            {
                self.is_panning = true;
                self.pressed_cell = None;
            }

            if self.is_panning {
                if let Some(last) = self.left_last_pos {
                    self.offset += pos - last;
                    self.clamp_offset(rect, cols, rows);
                }
            } else if !self.suppress_left_release {
                self.pressed_cell = hovered_cell;
            }
            self.left_last_pos = Some(pos);
        }

        if left_released || !left_down {
            if left_released
                && self.left_down
                && !self.is_panning
                && !self.suppress_left_release
                && let Some((c, r)) = hovered_cell.or(self.pressed_cell)
            {
                actions.push(BoardAction::RevealCell(c, r));
            }
            self.left_down = false;
            self.left_start_pos = None;
            self.left_last_pos = None;
            self.is_panning = false;
            self.pressed_cell = None;
            if !left_down {
                self.suppress_left_release = false;
            }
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
        let rect = Rect::from_min_size(pos2(0.0, 100.0), vec2(400.0, 400.0));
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

        let (cols_range, rows_range) = vp.visible_cell_range(rect, 30, 16);
        assert_eq!(cols_range, 2..6);
        assert_eq!(rows_range, 3..7);
    }

    #[test]
    fn clamp_offset_keeps_large_board_within_bounds() {
        let mut vp = BoardViewport::default();
        let rect = Rect::from_min_size(pos2(0.0, 0.0), vec2(800.0, 500.0));
        vp.base_cell_size = 40.0;
        vp.zoom = 1.0;
        vp.offset = vec2(500.0, -5000.0);
        vp.clamp_offset(rect, 30, 16);

        assert!(vp.offset.x <= BoardViewport::EDGE_PAD);
        assert!(vp.offset.y >= rect.height() - (16.0 * 40.0) - BoardViewport::EDGE_PAD);
    }

    #[test]
    fn fit_to_rect_fits_desktop_expert_30x16_grid() {
        let mut vp = BoardViewport::default();
        let rect = Rect::from_min_size(pos2(0.0, 0.0), vec2(920.0, 520.0));
        vp.fit_to_rect(rect, 30, 16);

        assert_eq!(vp.zoom, 1.0);
        let board = vp.board_rect(rect, 30, 16);
        assert!(board.width() <= rect.width() + 0.1);
        assert!(board.height() <= rect.height() + 0.1);
    }
}
