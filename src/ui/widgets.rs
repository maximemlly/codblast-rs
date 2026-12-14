use super::{input::Pointer, theme::*};
use macroquad::prelude::*;

pub struct Fonts {
    pub title: Font,
    pub body: Font,
}

impl Fonts {
    pub fn load() -> Self {
        let font = |b: &[u8]| load_ttf_font_from_bytes(b).expect("embedded font is valid");
        Self {
            title: font(include_bytes!("../../assets/fonts/Bungee-Regular.ttf")),
            body: font(include_bytes!("../../assets/fonts/Geo-Regular.ttf")),
        }
    }
}

pub fn text_width(font: &Font, s: &str, size: f32) -> f32 {
    measure_text(s, Some(font), size as u16, 1.0).width
}

pub fn text(font: &Font, s: &str, x: f32, y: f32, size: f32, color: Color) {
    let params = TextParams {
        font: Some(font),
        font_size: size as u16,
        color,
        ..Default::default()
    };
    draw_text_ex(s, x, y, params);
}

pub fn text_centered(font: &Font, s: &str, cx: f32, y: f32, size: f32, color: Color) {
    text(
        font,
        s,
        cx - text_width(font, s, size) / 2.0,
        y,
        size,
        color,
    );
}

/// Neon title: soft orange glow, light outline, orange fill.
pub fn glow_title(font: &Font, s: &str, cx: f32, y: f32, size: f32) {
    let glow = Color { a: 0.12, ..ACCENT };
    for i in 0..12 {
        let a = i as f32 / 12.0 * std::f32::consts::TAU;
        let d = size * 0.07;
        text_centered(font, s, cx + a.cos() * d, y + a.sin() * d, size, glow);
    }
    let o = (size * 0.02).max(1.0);
    for (dx, dy) in [(-o, 0.0), (o, 0.0), (0.0, -o), (0.0, o)] {
        text_centered(font, s, cx + dx, y + dy, size, TEXT);
    }
    text_centered(font, s, cx, y, size, ACCENT);
}

/// Draws a button; true when clicked this frame.
pub fn button(fonts: &Fonts, ptr: &Pointer, r: Rect, label: &str, primary: bool) -> bool {
    let hover = !ptr.touch && r.contains(ptr.pos);
    let (bg, fg) = match (primary, hover) {
        (true, false) => (ACCENT, BG),
        (true, true) => (Color::from_hex(0xFF7A33), BG),
        (false, false) => (CELL_EMPTY, TEXT),
        (false, true) => (Color::from_hex(0x33231a), TEXT),
    };
    draw_rectangle(r.x, r.y, r.w, r.h, bg);
    draw_rectangle_lines(r.x, r.y, r.w, r.h, 2.0, ACCENT);
    let size = r.h * 0.5;
    text_centered(
        &fonts.title,
        label,
        r.x + r.w / 2.0,
        r.y + r.h / 2.0 + size * 0.35,
        size,
        fg,
    );
    ptr.clicked_in(r)
}

/// Greedy word wrap.
pub fn wrap(font: &Font, s: &str, size: f32, max_w: f32) -> Vec<String> {
    let mut lines = Vec::new();
    let mut cur = String::new();
    for word in s.split_whitespace() {
        let next = if cur.is_empty() {
            word.to_owned()
        } else {
            format!("{cur} {word}")
        };
        if cur.is_empty() || text_width(font, &next, size) <= max_w {
            cur = next;
        } else {
            lines.push(std::mem::replace(&mut cur, word.to_owned()));
        }
    }
    if !cur.is_empty() {
        lines.push(cur);
    }
    lines
}
