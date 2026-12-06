use std::f32::consts::{FRAC_PI_4, TAU};

use egui::{Color32, Painter, Pos2, Shape, Stroke, Vec2, pos2, vec2};

use super::theme::ThemeMode;

/// Draws a crisp minimalist vector mine icon.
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
    painter.circle_filled(center + glint_offset, (body_r * 0.26).max(1.2), highlight_color);
}

/// Draws a clean geometric flag icon.
pub fn draw_flag(
    painter: &Painter,
    center: Pos2,
    size: f32,
    pole_color: Color32,
    flag_color: Color32,
) {
    let half = size * 0.5;
    let pole_x = center.x - half * 0.22;
    let top_y = center.y - half * 0.62;
    let bottom_y = center.y + half * 0.58;
    let stroke_w = (size * 0.11).max(1.5);

    // Flagpole
    painter.line_segment(
        [pos2(pole_x, top_y), pos2(pole_x, bottom_y)],
        Stroke::new(stroke_w, pole_color),
    );
    // Base
    painter.line_segment(
        [
            pos2(pole_x - half * 0.28, bottom_y),
            pos2(pole_x + half * 0.36, bottom_y),
        ],
        Stroke::new(stroke_w, pole_color),
    );

    // Pennant triangle
    let tip = pos2(center.x + half * 0.55, top_y + half * 0.32);
    let bottom_corner = pos2(pole_x, top_y + half * 0.64);
    let top_corner = pos2(pole_x, top_y);
    painter.add(Shape::convex_polygon(
        vec![top_corner, tip, bottom_corner],
        flag_color,
        Stroke::NONE,
    ));
}

/// Draws a red X overlay used on misflagged cells when a game is lost.
pub fn draw_wrong_flag_x(painter: &Painter, center: Pos2, size: f32, color: Color32) {
    let r = size * 0.34;
    let stroke = Stroke::new((size * 0.12).max(1.8), color);
    painter.line_segment([center + vec2(-r, -r), center + vec2(r, r)], stroke);
    painter.line_segment([center + vec2(r, -r), center + vec2(-r, r)], stroke);
}

/// Draws a minimalist shovel / dig target icon for the Dig mode toggle.
pub fn draw_dig_icon(painter: &Painter, center: Pos2, size: f32, color: Color32) {
    let r = size * 0.34;
    let stroke_w = (size * 0.11).max(1.6);
    let stroke = Stroke::new(stroke_w, color);

    // Diagonal handle + spade head
    let handle_start = center + vec2(r * 0.85, -r * 0.85);
    let handle_end = center + vec2(-r * 0.15, r * 0.15);
    painter.line_segment([handle_start, handle_end], stroke);

    let tip = center + vec2(-r * 0.95, r * 0.95);
    let left = center + vec2(-r * 0.72, -r * 0.08);
    let right = center + vec2(r * 0.08, r * 0.72);
    painter.add(Shape::convex_polygon(
        vec![left, tip, right],
        color,
        Stroke::NONE,
    ));
}

/// Draws a sun (in Dark mode, suggesting switch to Light) or crescent moon (in Light mode).
pub fn draw_theme_icon(
    painter: &Painter,
    center: Pos2,
    size: f32,
    current_theme: ThemeMode,
    color: Color32,
    bg_cutout: Color32,
) {
    let r = size * 0.25;
    let stroke = Stroke::new((size * 0.09).max(1.4), color);
    match current_theme {
        ThemeMode::Dark => {
            // Sun icon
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
        ThemeMode::Light => {
            // Crescent moon icon
            let outer_r = size * 0.36;
            painter.circle_filled(center, outer_r, color);
            painter.circle_filled(
                center + vec2(outer_r * 0.42, -outer_r * 0.28),
                outer_r * 0.82,
                bg_cutout,
            );
        }
    }
}

/// Draws a circular refresh/restart arrow.
pub fn draw_reset_icon(painter: &Painter, center: Pos2, size: f32, color: Color32) {
    let r = size * 0.34;
    let stroke = Stroke::new((size * 0.11).max(1.6), color);
    let steps = 18;
    let start_angle = -0.35f32;
    let end_angle = TAU * 0.78;
    let points: Vec<Pos2> = (0..=steps)
        .map(|i| {
            let t = i as f32 / steps as f32;
            let a = start_angle + t * (end_angle - start_angle);
            center + vec2(a.cos(), a.sin()) * r
        })
        .collect();
    painter.add(Shape::line(points, stroke));

    // Arrowhead at `start_angle`
    let tip = center + vec2(start_angle.cos(), start_angle.sin()) * r;
    let wing_a = tip + vec2(-size * 0.16, -size * 0.02);
    let wing_b = tip + vec2(size * 0.01, -size * 0.17);
    painter.add(Shape::convex_polygon(
        vec![tip + vec2(size * 0.04, size * 0.06), wing_a, wing_b],
        color,
        Stroke::NONE,
    ));
}

/// Draws a four-corner "fit to view" icon.
pub fn draw_fit_icon(painter: &Painter, center: Pos2, size: f32, color: Color32) {
    let r = size * 0.36;
    let arm = size * 0.18;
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

/// Draws a circular arc progress indicator around a cell during long-press flagging.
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
            center + Vec2::new(a.cos(), a.sin()) * radius
        })
        .collect();

    painter.circle_stroke(center, radius, Stroke::new(2.0, color.gamma_multiply(0.25)));
    painter.add(Shape::line(points, Stroke::new(3.0, color)));
}
