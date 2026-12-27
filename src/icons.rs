//! Hand-drawn vector icons, painted directly so they stay crisp and match the
//! palette at any DPI.

use eframe::egui::{Color32, Painter, Pos2, Rect, Stroke};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Icon {
    ChevronLeft,
    ChevronRight,
    Gear,
    Minus,
    Plus,
    Close,
    Pencil,
    Trash,
    Check,
    Info,
    Mark,
}

pub fn paint_icon(painter: &Painter, icon: Icon, rect: Rect, color: Color32, stroke_width: f32) {
    let center = rect.center();
    let scale = rect.width().min(rect.height()) * 0.5;
    let stroke = Stroke::new(stroke_width, color);
    let point = |x: f32, y: f32| Pos2::new(center.x + x * scale, center.y + y * scale);
    let line = |a: (f32, f32), b: (f32, f32)| {
        painter.line_segment([point(a.0, a.1), point(b.0, b.1)], stroke);
    };

    match icon {
        Icon::ChevronLeft => {
            line((0.24, -0.48), (-0.24, 0.0));
            line((-0.24, 0.0), (0.24, 0.48));
        }
        Icon::ChevronRight => {
            line((-0.24, -0.48), (0.24, 0.0));
            line((0.24, 0.0), (-0.24, 0.48));
        }
        Icon::Gear => {
            painter.circle_stroke(center, 0.26 * scale, stroke);
            for i in 0..8 {
                let angle = std::f32::consts::TAU * i as f32 / 8.0;
                let (sin, cos) = angle.sin_cos();
                painter.line_segment(
                    [point(cos * 0.42, sin * 0.42), point(cos * 0.64, sin * 0.64)],
                    stroke,
                );
            }
        }
        Icon::Minus => line((-0.55, 0.0), (0.55, 0.0)),
        Icon::Plus => {
            line((-0.55, 0.0), (0.55, 0.0));
            line((0.0, -0.55), (0.0, 0.55));
        }
        Icon::Close => {
            line((-0.45, -0.45), (0.45, 0.45));
            line((0.45, -0.45), (-0.45, 0.45));
        }
        Icon::Pencil => {
            line((-0.48, 0.48), (0.34, -0.34));
            line((0.18, -0.18), (0.44, -0.44));
            line((-0.32, 0.18), (-0.18, 0.32));
        }
        Icon::Trash => {
            line((-0.50, -0.32), (0.50, -0.32));
            line((-0.18, -0.32), (-0.18, -0.48));
            line((-0.18, -0.48), (0.18, -0.48));
            line((0.18, -0.48), (0.18, -0.32));
            line((-0.36, -0.32), (-0.28, 0.48));
            line((-0.28, 0.48), (0.28, 0.48));
            line((0.28, 0.48), (0.36, -0.32));
            line((-0.11, -0.08), (-0.09, 0.28));
            line((0.11, -0.08), (0.09, 0.28));
        }
        Icon::Check => {
            line((-0.52, 0.02), (-0.16, 0.38));
            line((-0.16, 0.38), (0.55, -0.38));
        }
        Icon::Info => {
            painter.circle_stroke(center, 0.55 * scale, stroke);
            line((0.0, -0.05), (0.0, 0.34));
            painter.circle_filled(point(0.0, -0.32), 0.075 * scale, color);
        }
        Icon::Mark => {
            painter.circle_stroke(center, 0.50 * scale, stroke);
            painter.circle_filled(center, 0.18 * scale, color);
            painter.line_segment([point(0.25, -0.25), point(0.5, -0.5)], stroke);
        }
    }
}
