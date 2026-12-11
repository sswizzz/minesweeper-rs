use std::f32::consts::{FRAC_PI_4, TAU};

use egui::{Color32, Painter, Pos2, Rect, Shape, Stroke, StrokeKind, pos2, vec2};

use super::theme::{ThemeMode, ThemePalette};

/// Reactive expression for the classic Minesweeper smiley reset button.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SmileyMood {
    Happy,
    Surprised,
    Cool,
    Dead,
}

/// Draws a classic sharp 45°-mitered 3D raised or sunken bevel rectangle.
pub fn draw_bevel_rect(
    painter: &Painter,
    rect: Rect,
    thickness: f32,
    light: Color32,
    dark: Color32,
    fill: Color32,
    raised: bool,
) {
    if rect.width() <= 0.0 || rect.height() <= 0.0 {
        return;
    }

    let t = thickness.min(rect.width() * 0.45).min(rect.height() * 0.45).max(1.0);
    let tl_color = if raised { light } else { dark };
    let br_color = if raised { dark } else { light };

    painter.rect_filled(rect, 0.0, fill);

    let min = rect.min;
    let max = rect.max;
    let in_min = pos2(min.x + t, min.y + t);
    let in_max = pos2(max.x - t, max.y - t);

    // Top trapezoid
    painter.add(Shape::convex_polygon(
        vec![min, pos2(max.x, min.y), pos2(in_max.x, in_min.y), in_min],
        tl_color,
        Stroke::NONE,
    ));
    // Left trapezoid
    painter.add(Shape::convex_polygon(
        vec![min, in_min, pos2(in_min.x, in_max.y), pos2(min.x, max.y)],
        tl_color,
        Stroke::NONE,
    ));
    // Bottom trapezoid
    painter.add(Shape::convex_polygon(
        vec![
            pos2(min.x, max.y),
            pos2(in_min.x, in_max.y),
            in_max,
            max,
        ],
        br_color,
        Stroke::NONE,
    ));
    // Right trapezoid
    painter.add(Shape::convex_polygon(
        vec![
            pos2(max.x, min.y),
            max,
            in_max,
            pos2(in_max.x, in_min.y),
        ],
        br_color,
        Stroke::NONE,
    ));
}

/// Draws a classic 3-digit 7-segment LED counter (clamped to `-99..=999`).
pub fn draw_seven_segment_display(
    painter: &Painter,
    rect: Rect,
    value: isize,
    bg: Color32,
    seg_off: Color32,
    seg_on: Color32,
) {
    painter.rect_filled(rect, 0.0, bg);

    let clamped = value.clamp(-99, 999);
    let digits: [Option<u8>; 3] = if clamped < 0 {
        let abs = (-clamped) as u8;
        [None, Some(abs / 10), Some(abs % 10)]
    } else {
        let v = clamped as u16;
        [Some((v / 100) as u8), Some(((v / 10) % 10) as u8), Some((v % 10) as u8)]
    };

    let pad_x = rect.width() * 0.07;
    let pad_y = rect.height() * 0.12;
    let inner = rect.shrink2(vec2(pad_x, pad_y));
    let gap = inner.width() * 0.07;
    let slot_w = (inner.width() - gap * 2.0) / 3.0;

    for (idx, digit) in digits.iter().enumerate() {
        let x0 = inner.min.x + idx as f32 * (slot_w + gap);
        let slot = Rect::from_min_size(pos2(x0, inner.min.y), vec2(slot_w, inner.height()));
        let mask = match digit {
            None => 0b0000_0001, // Minus sign uses middle segment (g)
            Some(d) => seven_segment_mask(*d),
        };
        draw_single_digit_segments(painter, slot, mask, seg_off, seg_on);
    }
}

const fn seven_segment_mask(d: u8) -> u8 {
    // Bit order: a(6) b(5) c(4) d(3) e(2) f(1) g(0)
    match d {
        0 => 0b0111_1110,
        1 => 0b0011_0000,
        2 => 0b0110_1101,
        3 => 0b0111_1001,
        4 => 0b0011_0011,
        5 => 0b0101_1011,
        6 => 0b0101_1111,
        7 => 0b0111_0000,
        8 => 0b0111_1111,
        9 => 0b0111_1011,
        _ => 0,
    }
}

fn draw_single_digit_segments(
    painter: &Painter,
    slot: Rect,
    mask: u8,
    seg_off: Color32,
    seg_on: Color32,
) {
    let w = slot.width();
    let h = slot.height();
    let t = (w * 0.22).max(2.0);
    let half_t = t * 0.5;
    let gap = (t * 0.22).max(0.8);

    let x0 = slot.min.x;
    let x1 = slot.max.x;
    let y0 = slot.min.y;
    let ym = slot.center().y;
    let y1 = slot.max.y;

    let h_seg = |y_center: f32, left: f32, right: f32| -> Vec<Pos2> {
        let l = left + gap;
        let r = right - gap;
        vec![
            pos2(l, y_center),
            pos2(l + half_t, y_center - half_t),
            pos2(r - half_t, y_center - half_t),
            pos2(r, y_center),
            pos2(r - half_t, y_center + half_t),
            pos2(l + half_t, y_center + half_t),
        ]
    };

    let v_seg = |x_center: f32, top: f32, bottom: f32| -> Vec<Pos2> {
        let tp = top + gap;
        let bt = bottom - gap;
        vec![
            pos2(x_center, tp),
            pos2(x_center + half_t, tp + half_t),
            pos2(x_center + half_t, bt - half_t),
            pos2(x_center, bt),
            pos2(x_center - half_t, bt - half_t),
            pos2(x_center - half_t, tp + half_t),
        ]
    };

    let segments = [
        (6, h_seg(y0 + half_t, x0 + half_t, x1 - half_t)), // a (top)
        (5, v_seg(x1 - half_t, y0 + half_t, ym)),          // b (top-right)
        (4, v_seg(x1 - half_t, ym, y1 - half_t)),          // c (bottom-right)
        (3, h_seg(y1 - half_t, x0 + half_t, x1 - half_t)), // d (bottom)
        (2, v_seg(x0 + half_t, ym, y1 - half_t)),          // e (bottom-left)
        (1, v_seg(x0 + half_t, y0 + half_t, ym)),          // f (top-left)
        (0, h_seg(ym, x0 + half_t, x1 - half_t)),          // g (middle)
    ];

    let _ = h;
    for (bit, pts) in segments {
        let active = (mask & (1 << bit)) != 0;
        let color = if active { seg_on } else { seg_off };
        painter.add(Shape::convex_polygon(pts, color, Stroke::NONE));
    }
}

/// Draws the iconic yellow/gold Minesweeper smiley face for the reset button.
pub fn draw_smiley(
    painter: &Painter,
    center: Pos2,
    radius: f32,
    mood: SmileyMood,
    face_fill: Color32,
    outline: Color32,
) {
    let stroke_w = (radius * 0.12).max(1.2);
    painter.circle_filled(center, radius, face_fill);
    painter.circle_stroke(center, radius, Stroke::new(stroke_w, outline));

    let eye_dx = radius * 0.34;
    let eye_y = center.y - radius * 0.22;
    let eye_r = (radius * 0.12).max(1.4);

    match mood {
        SmileyMood::Happy => {
            painter.circle_filled(pos2(center.x - eye_dx, eye_y), eye_r, outline);
            painter.circle_filled(pos2(center.x + eye_dx, eye_y), eye_r, outline);
            draw_smile_arc(painter, center, radius, true, outline, stroke_w);
        }
        SmileyMood::Surprised => {
            painter.circle_filled(pos2(center.x - eye_dx, eye_y), eye_r * 1.1, outline);
            painter.circle_filled(pos2(center.x + eye_dx, eye_y), eye_r * 1.1, outline);
            painter.circle_stroke(
                pos2(center.x, center.y + radius * 0.34),
                radius * 0.20,
                Stroke::new(stroke_w, outline),
            );
        }
        SmileyMood::Cool => {
            // Classic black sunglasses
            let lens_w = radius * 0.38;
            let lens_h = radius * 0.26;
            let left_lens = Rect::from_center_size(
                pos2(center.x - radius * 0.31, eye_y + radius * 0.04),
                vec2(lens_w, lens_h),
            );
            let right_lens = Rect::from_center_size(
                pos2(center.x + radius * 0.31, eye_y + radius * 0.04),
                vec2(lens_w, lens_h),
            );
            painter.rect_filled(left_lens, 1.5, outline);
            painter.rect_filled(right_lens, 1.5, outline);
            painter.line_segment(
                [
                    pos2(center.x - radius * 0.85, eye_y),
                    pos2(center.x + radius * 0.85, eye_y),
                ],
                Stroke::new(stroke_w, outline),
            );
            draw_smile_arc(painter, center, radius, true, outline, stroke_w);
        }
        SmileyMood::Dead => {
            let xr = radius * 0.14;
            let x_stroke = Stroke::new(stroke_w, outline);
            for sign in [-1.0f32, 1.0] {
                let ec = pos2(center.x + sign * eye_dx, eye_y);
                painter.line_segment([ec + vec2(-xr, -xr), ec + vec2(xr, xr)], x_stroke);
                painter.line_segment([ec + vec2(xr, -xr), ec + vec2(-xr, xr)], x_stroke);
            }
            draw_smile_arc(painter, center, radius, false, outline, stroke_w);
        }
    }
}

fn draw_smile_arc(
    painter: &Painter,
    center: Pos2,
    radius: f32,
    smile: bool,
    color: Color32,
    stroke_w: f32,
) {
    let steps = 10;
    let arc_r = radius * 0.48;
    let (y_offset, start_a, end_a) = if smile {
        (radius * 0.06, 0.35f32, std::f32::consts::PI - 0.35)
    } else {
        (radius * 0.68, std::f32::consts::PI + 0.4, TAU - 0.4)
    };
    let origin = pos2(center.x, center.y + y_offset);
    let points: Vec<Pos2> = (0..=steps)
        .map(|i| {
            let t = i as f32 / steps as f32;
            let a = start_a + t * (end_a - start_a);
            origin + vec2(a.cos(), a.sin()) * arc_r
        })
        .collect();
    painter.add(Shape::line(points, Stroke::new(stroke_w, color)));
}

/// Draws a crisp classic vector mine icon.
pub fn draw_mine(
    painter: &Painter,
    center: Pos2,
    radius: f32,
    body_color: Color32,
    highlight_color: Color32,
) {
    let body_r = radius * 0.56;
    let spike_inner = body_r * 0.65;
    let spike_outer = radius * 0.96;
    let spike_stroke = Stroke::new((radius * 0.17).max(1.4), body_color);

    for i in 0..8 {
        let angle = (i as f32) * FRAC_PI_4;
        let dir = vec2(angle.cos(), angle.sin());
        painter.line_segment(
            [center + dir * spike_inner, center + dir * spike_outer],
            spike_stroke,
        );
    }

    painter.circle_filled(center, body_r, body_color);
    let glint_offset = vec2(-body_r * 0.3, -body_r * 0.3);
    painter.circle_filled(center + glint_offset, (body_r * 0.25).max(1.2), highlight_color);
}

/// Draws an iconic classic Minesweeper flag with stepped base and triangular pennant.
pub fn draw_flag(
    painter: &Painter,
    center: Pos2,
    size: f32,
    pole_color: Color32,
    flag_color: Color32,
) {
    let half = size * 0.5;
    let pole_x = center.x + half * 0.05;
    let top_y = center.y - half * 0.65;
    let bottom_y = center.y + half * 0.56;
    let stroke_w = (size * 0.10).max(1.5);

    // Flagpole
    painter.line_segment(
        [pos2(pole_x, top_y), pos2(pole_x, bottom_y)],
        Stroke::new(stroke_w, pole_color),
    );

    // Stepped classic base
    let base_top = Rect::from_min_max(
        pos2(pole_x - half * 0.28, bottom_y - half * 0.16),
        pos2(pole_x + half * 0.28, bottom_y),
    );
    let base_bot = Rect::from_min_max(
        pos2(pole_x - half * 0.48, bottom_y),
        pos2(pole_x + half * 0.48, bottom_y + half * 0.18),
    );
    painter.rect_filled(base_top, 0.0, pole_color);
    painter.rect_filled(base_bot, 0.0, pole_color);

    // Classic left-pointing pennant
    let tip = pos2(pole_x - half * 0.58, top_y + half * 0.28);
    let bottom_corner = pos2(pole_x + stroke_w * 0.25, top_y + half * 0.56);
    let top_corner = pos2(pole_x + stroke_w * 0.25, top_y);
    painter.add(Shape::convex_polygon(
        vec![top_corner, bottom_corner, tip],
        flag_color,
        Stroke::NONE,
    ));
}

/// Draws a chunky classic pixel-art Minesweeper digit (`1..=8`) centered in `tile_rect`.
pub fn draw_classic_digit(painter: &Painter, tile_rect: Rect, digit: u8, color: Color32) {
    let Some(rows) = classic_digit_bitmap(digit) else {
        return;
    };

    const COLS: usize = 7;
    const ROWS: usize = 9;

    let glyph_h = tile_rect.height() * 0.64;
    let px = (glyph_h / ROWS as f32).min((tile_rect.width() * 0.62) / COLS as f32);
    if px <= 0.5 {
        return;
    }

    let total_w = COLS as f32 * px;
    let total_h = ROWS as f32 * px;
    let origin = pos2(
        tile_rect.center().x - total_w * 0.5,
        tile_rect.center().y - total_h * 0.5,
    );

    for (r, &bits) in rows.iter().enumerate() {
        let y0 = origin.y + r as f32 * px;
        let y1 = y0 + px;
        let mut c = 0usize;
        while c < COLS {
            let bit = 1u8 << (COLS - 1 - c);
            if (bits & bit) != 0 {
                let start = c;
                while c < COLS && (bits & (1u8 << (COLS - 1 - c))) != 0 {
                    c += 1;
                }
                let x0 = origin.x + start as f32 * px;
                let x1 = origin.x + c as f32 * px;
                painter.rect_filled(Rect::from_min_max(pos2(x0, y0), pos2(x1, y1)), 0.0, color);
            } else {
                c += 1;
            }
        }
    }
}

const fn classic_digit_bitmap(digit: u8) -> Option<[u8; 9]> {
    match digit {
        1 => Some([
            0b000_1100,
            0b001_1100,
            0b011_1100,
            0b000_1100,
            0b000_1100,
            0b000_1100,
            0b000_1100,
            0b011_1111,
            0b011_1111,
        ]),
        2 => Some([
            0b011_1110,
            0b111_1111,
            0b110_0011,
            0b000_0111,
            0b001_1110,
            0b011_1000,
            0b111_0000,
            0b111_1111,
            0b111_1111,
        ]),
        3 => Some([
            0b011_1110,
            0b111_1111,
            0b110_0011,
            0b001_1110,
            0b001_1110,
            0b000_0011,
            0b110_0011,
            0b111_1111,
            0b011_1110,
        ]),
        4 => Some([
            0b000_1110,
            0b001_1110,
            0b011_0110,
            0b110_0110,
            0b111_1111,
            0b111_1111,
            0b000_0110,
            0b000_0110,
            0b000_0110,
        ]),
        5 => Some([
            0b111_1111,
            0b111_1111,
            0b110_0000,
            0b111_1110,
            0b111_1111,
            0b000_0011,
            0b110_0011,
            0b111_1111,
            0b011_1110,
        ]),
        6 => Some([
            0b011_1110,
            0b111_1111,
            0b110_0000,
            0b111_1110,
            0b111_1111,
            0b110_0011,
            0b110_0011,
            0b111_1111,
            0b011_1110,
        ]),
        7 => Some([
            0b111_1111,
            0b111_1111,
            0b000_0011,
            0b000_0110,
            0b000_1100,
            0b001_1000,
            0b001_1000,
            0b001_1000,
            0b001_1000,
        ]),
        8 => Some([
            0b011_1110,
            0b111_1111,
            0b110_0011,
            0b011_1110,
            0b011_1110,
            0b110_0011,
            0b110_0011,
            0b111_1111,
            0b011_1110,
        ]),
        _ => None,
    }
}

/// Draws a red X overlay used on misflagged cells when a game is lost.
pub fn draw_wrong_flag_x(painter: &Painter, center: Pos2, size: f32, color: Color32) {
    let r = size * 0.34;
    let stroke = Stroke::new((size * 0.12).max(1.8), color);
    painter.line_segment([center + vec2(-r, -r), center + vec2(r, r)], stroke);
    painter.line_segment([center + vec2(r, -r), center + vec2(-r, r)], stroke);
}

/// Draws the active theme indicator icon (Crescent Moon = Dark, Eclipse Ring = OLED, Sun = Light).
pub fn draw_theme_icon(
    painter: &Painter,
    center: Pos2,
    size: f32,
    current_theme: ThemeMode,
    color: Color32,
    bg_cutout: Color32,
) {
    let r = size * 0.24;
    let stroke = Stroke::new((size * 0.09).max(1.4), color);
    match current_theme {
        ThemeMode::Dark => {
            let outer_r = size * 0.35;
            painter.circle_filled(center, outer_r, color);
            painter.circle_filled(
                center + vec2(outer_r * 0.42, -outer_r * 0.28),
                outer_r * 0.82,
                bg_cutout,
            );
        }
        ThemeMode::Oled => {
            // High-contrast eclipse ring with pure-black center
            let outer_r = size * 0.35;
            painter.circle_filled(center, outer_r, Color32::BLACK);
            painter.circle_stroke(center, outer_r, Stroke::new((size * 0.11).max(1.6), color));
            painter.circle_filled(
                center + vec2(outer_r * 0.42, -outer_r * 0.42),
                (size * 0.07).max(1.2),
                color,
            );
        }
        ThemeMode::Light => {
            painter.circle_filled(center, r, color);
            for i in 0..8 {
                let angle = (i as f32) * FRAC_PI_4;
                let dir = vec2(angle.cos(), angle.sin());
                painter.line_segment(
                    [center + dir * (r * 1.45), center + dir * (r * 2.0)],
                    stroke,
                );
            }
        }
    }
}

/// Draws a gear icon for Settings.
pub fn draw_settings_icon(painter: &Painter, center: Pos2, size: f32, color: Color32) {
    let r_inner = size * 0.22;
    let r_ring = size * 0.29;
    let r_tooth = size * 0.42;
    let stroke_ring = Stroke::new((size * 0.11).max(1.6), color);
    let tooth_stroke = Stroke::new((size * 0.13).max(1.8), color);

    painter.circle_stroke(center, r_ring, stroke_ring);
    for i in 0..8 {
        let angle = (i as f32) * FRAC_PI_4;
        let dir = vec2(angle.cos(), angle.sin());
        painter.line_segment([center + dir * r_inner, center + dir * r_tooth], tooth_stroke);
    }
}

/// Draws a crisp `×` close icon.
pub fn draw_close_icon(painter: &Painter, center: Pos2, size: f32, color: Color32) {
    let r = size * 0.30;
    let stroke = Stroke::new((size * 0.12).max(1.6), color);
    painter.line_segment([center + vec2(-r, -r), center + vec2(r, r)], stroke);
    painter.line_segment([center + vec2(r, -r), center + vec2(-r, r)], stroke);
}

/// Draws a four-corner "fit to view" icon.
pub fn draw_fit_icon(painter: &Painter, center: Pos2, size: f32, color: Color32) {
    let r = size * 0.35;
    let arm = size * 0.17;
    let stroke = Stroke::new((size * 0.10).max(1.5), color);

    let corners = [
        (vec2(-r, -r), vec2(arm, 0.0), vec2(0.0, arm)),
        (vec2(r, -r), vec2(-arm, 0.0), vec2(0.0, arm)),
        (vec2(-r, r), vec2(arm, 0.0), vec2(0.0, -arm)),
        (vec2(r, r), vec2(-arm, 0.0), vec2(0.0, -arm)),
    ];

    for (corner, dx, dy) in corners {
        let p = center + corner;
        painter.line_segment([p, p + dx], stroke);
        painter.line_segment([p, p + dy], stroke);
    }
}

/// Draws a counter-clockwise circular arrow icon for replaying the same board.
pub fn draw_replay_icon(painter: &Painter, center: Pos2, size: f32, color: Color32) {
    let r = size * 0.36;
    let stroke_w = (size * 0.13).max(1.6);
    let stroke = Stroke::new(stroke_w, color);

    // 265-degree arc from ~135° to ~40° (counter-clockwise visual sweep)
    let start_a = -std::f32::consts::FRAC_PI_4 * 3.0;
    let sweep = TAU * 0.72;
    let steps = 18;
    let points: Vec<Pos2> = (0..=steps)
        .map(|i| {
            let t = i as f32 / steps as f32;
            let a = start_a - t * sweep;
            center + vec2(a.cos(), a.sin()) * r
        })
        .collect();
    painter.add(Shape::line(points, stroke));

    // Arrowhead at the start of the arc pointing counter-clockwise
    let tip = center + vec2(start_a.cos(), start_a.sin()) * r;
    let head = size * 0.22;
    painter.add(Shape::convex_polygon(
        vec![
            tip,
            tip + vec2(head * 0.95, -head * 0.15),
            tip + vec2(head * 0.10, head * 0.90),
        ],
        color,
        Stroke::NONE,
    ));
}

/// Draws a crisp classic `+` icon for starting a new random game.
pub fn draw_new_game_icon(painter: &Painter, center: Pos2, size: f32, color: Color32) {
    let arm = size * 0.34;
    let stroke = Stroke::new((size * 0.15).max(1.8), color);
    painter.line_segment([pos2(center.x - arm, center.y), pos2(center.x + arm, center.y)], stroke);
    painter.line_segment([pos2(center.x, center.y - arm), pos2(center.x, center.y + arm)], stroke);
}

/// Renders a flagged cell after the match ends, clearly distinguishing true bombs vs false flags.
pub fn draw_finished_flag_cell(
    painter: &Painter,
    tile: Rect,
    has_mine: bool,
    palette: &ThemePalette,
) {
    let fill = if has_mine {
        palette.cell_correct_flag
    } else {
        palette.cell_wrong_flag
    };
    painter.rect_filled(tile, 0.0, fill);
    painter.rect_stroke(
        tile,
        0.0,
        Stroke::new(1.0, palette.cell_grid_line),
        StrokeKind::Inside,
    );

    if has_mine {
        // Correctly flagged bomb: show the mine clearly plus a mini flag badge at top-right.
        draw_mine(
            painter,
            tile.center() + vec2(-tile.width() * 0.08, tile.height() * 0.08),
            tile.width() * 0.27,
            palette.mine_body,
            fill,
        );
        draw_flag(
            painter,
            tile.center() + vec2(tile.width() * 0.22, -tile.height() * 0.20),
            tile.width() * 0.42,
            palette.flag_pole,
            palette.flag_accent,
        );
    } else {
        // Wrongly flagged safe cell: flag crossed out with a bold X (no mine underneath).
        draw_flag(
            painter,
            tile.center(),
            tile.width() * 0.56,
            palette.flag_pole,
            palette.flag_accent,
        );
        draw_wrong_flag_x(
            painter,
            tile.center(),
            tile.width() * 0.68,
            palette.loss_accent,
        );
    }
}

/// Draws a circular arc progress indicator around a cell during long-press flagging.
#[cfg(target_os = "android")]
pub fn draw_progress_ring(
    painter: &Painter,
    center: Pos2,
    radius: f32,
    progress: f32,
    color: Color32,
) {
    let clamped = progress.clamp(0.0, 1.0);
    if clamped <= 0.01 {
        return;
    }

    let steps = ((clamped * 28.0).ceil() as usize).max(4);
    let start_angle = -std::f32::consts::FRAC_PI_2;
    let sweep = TAU * clamped;
    let points: Vec<Pos2> = (0..=steps)
        .map(|i| {
            let t = i as f32 / steps as f32;
            let a = start_angle + t * sweep;
            center + egui::Vec2::new(a.cos(), a.sin()) * radius
        })
        .collect();

    painter.circle_stroke(center, radius, Stroke::new(2.0, color.gamma_multiply(0.25)));
    painter.add(Shape::line(points, Stroke::new(3.0, color)));
}
