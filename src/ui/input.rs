use macroquad::prelude::*;

/// Unified mouse/touch pointer, updated once per frame.
#[derive(Default)]
pub struct Pointer {
    pub pos: Vec2,
    pub down: bool,
    pub pressed: bool,
    pub released: bool,
    pub touch: bool,
}

impl Pointer {
    pub fn update(&mut self) {
        let (pos, down) = if let Some(t) = touches().first() {
            self.touch = true;
            let active = matches!(
                t.phase,
                TouchPhase::Started | TouchPhase::Moved | TouchPhase::Stationary
            );
            (t.position, active)
        } else {
            let (x, y) = mouse_position();
            let down = is_mouse_button_down(MouseButton::Left);
            if down || self.pos != vec2(x, y) {
                self.touch = false;
            }
            (vec2(x, y), down)
        };
        self.pressed = down && !self.down;
        self.released = !down && self.down;
        self.down = down;
        self.pos = pos;
    }

    pub fn clicked_in(&self, r: Rect) -> bool {
        self.released && r.contains(self.pos)
    }
}
