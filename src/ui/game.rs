use super::{layout::Layout, particles::Effects, theme::*};
use crate::core::{GameState, Outcome, SIZE, Shape};
use macroquad::prelude::*;

struct Drag {
    slot: usize,
    center: Vec2,
}

/// The playing screen: board, tray and drag & drop.
pub struct Game {
    pub state: GameState,
    drag: Option<Drag>,
    was_down: bool,
    last_pos: Vec2,
    touch: bool,
    fx: Effects,
}

impl Game {
    pub fn new(seed: u64) -> Self {
        Self {
            state: GameState::new(seed),
            drag: None,
            was_down: false,
            last_pos: Vec2::ZERO,
            touch: false,
            fx: Effects::default(),
        }
    }

    /// Unified mouse/touch pointer: `(position, is_down)`.
    fn pointer(&mut self) -> (Vec2, bool) {
        if let Some(t) = touches().first() {
            self.touch = true;
            self.last_pos = t.position;
            return (
                t.position,
                matches!(
                    t.phase,
                    TouchPhase::Started | TouchPhase::Moved | TouchPhase::Stationary
                ),
            );
        }
        let (x, y) = mouse_position();
        if self.last_pos != vec2(x, y) || is_mouse_button_down(MouseButton::Left) {
            self.touch = false;
        }
        self.last_pos = vec2(x, y);
        (self.last_pos, is_mouse_button_down(MouseButton::Left))
    }

    /// Held piece is lifted above the finger on touch screens so it stays visible.
    fn lift(&self, layout: &Layout) -> Vec2 {
        if self.touch {
            vec2(0.0, -layout.cell * 1.5)
        } else {
            Vec2::ZERO
        }
    }

    /// Handles input; returns the outcome when a piece was placed.
    pub fn update(&mut self) -> Option<Outcome> {
        let layout = Layout::new(screen_width(), screen_height());
        self.fx.update(get_frame_time());
        let (pos, down) = self.pointer();
        let (pressed, released) = (down && !self.was_down, !down && self.was_down);
        self.was_down = down;

        if self.state.game_over {
            self.drag = None;
            return None;
        }
        if pressed
            && let Some(slot) = layout.pick_slot(pos)
            && self.state.tray[slot].is_some()
        {
            self.drag = Some(Drag { slot, center: pos });
        }
        let lift = self.lift(&layout);
        if let Some(d) = &mut self.drag {
            d.center = pos + lift;
        }
        if released && let Some(d) = self.drag.take() {
            let shape = self.state.tray[d.slot]?.shape;
            let (row, col) = layout.drop_cell(d.center, shape)?;
            let outcome = self.state.place(d.slot, row, col)?;
            self.spawn_fx(&layout, &outcome);
            return Some(outcome);
        }
        None
    }

    fn spawn_fx(&mut self, l: &Layout, o: &Outcome) {
        let half = vec2(l.cell, l.cell) / 2.0;
        for &(r, c, color) in &o.cleared {
            self.fx.burst(l.cell_pos(r, c) + half, piece_color(color));
        }
        if o.points > 0 {
            let mid = l.board + vec2(l.board_size(), l.board_size()) / 2.0;
            self.fx.popup(mid, format!("+{}", o.points));
        }
    }

    pub fn draw(&self) {
        let layout = Layout::new(screen_width(), screen_height());
        clear_background(BG);
        self.draw_header(&layout);
        self.draw_board(&layout);
        self.draw_tray(&layout);
        self.draw_drag(&layout);
        self.fx.draw(ACCENT, layout.cell * 0.9);
    }

    fn draw_header(&self, l: &Layout) {
        let txt = format!("SCORE {}", self.state.score);
        let size = l.header_h * 0.55;
        let dim = measure_text(&txt, None, size as u16, 1.0);
        draw_text(
            &txt,
            (screen_width() - dim.width) / 2.0,
            l.board.y - l.header_h * 0.3,
            size,
            TEXT,
        );
    }

    fn draw_board(&self, l: &Layout) {
        let s = l.board_size();
        draw_rectangle(l.board.x - 4.0, l.board.y - 4.0, s + 8.0, s + 8.0, BOARD_BG);
        for r in 0..SIZE {
            for c in 0..SIZE {
                let p = l.cell_pos(r, c);
                match self.state.grid.get(r, c) {
                    Some(color) => draw_block(p, l.cell, piece_color(color), 1.0),
                    None => {
                        draw_rectangle(p.x + 1.0, p.y + 1.0, l.cell - 2.0, l.cell - 2.0, CELL_EMPTY)
                    }
                }
            }
        }
    }

    fn draw_tray(&self, l: &Layout) {
        for (i, piece) in self.state.tray.iter().enumerate() {
            let Some(p) = piece else { continue };
            if self.drag.as_ref().is_some_and(|d| d.slot == i) {
                continue;
            }
            draw_shape(
                p.shape,
                l.tray_piece_pos(i, p.shape),
                l.tray_cell(),
                piece_color(p.color),
                1.0,
            );
        }
    }

    fn draw_drag(&self, l: &Layout) {
        let Some(d) = &self.drag else { return };
        let Some(p) = self.state.tray[d.slot] else {
            return;
        };
        if let Some((row, col)) = l.drop_cell(d.center, p.shape)
            && self.state.can_place(d.slot, row, col)
        {
            draw_shape(p.shape, l.cell_pos(row, col), l.cell, GHOST_OK, 0.3);
        }
        let size = vec2(p.shape.width() as f32, p.shape.height() as f32) * l.cell;
        draw_shape(
            p.shape,
            d.center - size / 2.0,
            l.cell,
            piece_color(p.color),
            0.9,
        );
    }
}

pub fn draw_shape(shape: Shape, pos: Vec2, cell: f32, color: Color, alpha: f32) {
    for (r, c) in shape.cells() {
        draw_block(pos + vec2(c as f32, r as f32) * cell, cell, color, alpha);
    }
}

/// One beveled block (light top edge, dark bottom edge).
pub fn draw_block(p: Vec2, cell: f32, color: Color, alpha: f32) {
    let g = (cell * 0.04).max(1.0);
    let (x, y, s) = (p.x + g, p.y + g, cell - 2.0 * g);
    let with = |c: Color| Color {
        a: c.a * alpha,
        ..c
    };
    draw_rectangle(x, y, s, s, with(color));
    let b = (cell * 0.1).max(2.0);
    draw_rectangle(x, y, s, b, with(Color::new(1.0, 1.0, 1.0, 0.28)));
    draw_rectangle(x, y + s - b, s, b, with(Color::new(0.0, 0.0, 0.0, 0.3)));
}
