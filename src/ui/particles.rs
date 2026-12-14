use macroquad::prelude::*;
use macroquad::rand::gen_range;

struct Particle {
    pos: Vec2,
    vel: Vec2,
    life: f32,
    decay: f32,
    size: f32,
    color: Color,
}

struct Popup {
    pos: Vec2,
    text: String,
    life: f32,
}

/// Cell-clear explosion + floating "+points" text. Speeds are per 1/60 s like the JS version.
#[derive(Default)]
pub struct Effects {
    particles: Vec<Particle>,
    popups: Vec<Popup>,
}

const PER_CELL: usize = 10;

impl Effects {
    pub fn burst(&mut self, center: Vec2, color: Color) {
        for _ in 0..PER_CELL {
            self.particles.push(Particle {
                pos: center,
                vel: vec2(gen_range(-6.0, 6.0), gen_range(-6.0, 6.0)),
                life: 1.0,
                decay: gen_range(0.02, 0.05),
                size: gen_range(2.0, 6.0),
                color,
            });
        }
    }

    pub fn popup(&mut self, pos: Vec2, text: String) {
        self.popups.push(Popup {
            pos,
            text,
            life: 1.0,
        });
    }

    pub fn update(&mut self, dt: f32) {
        let k = dt * 60.0;
        for p in &mut self.particles {
            p.pos += p.vel * k;
            p.vel.y += 0.1 * k;
            p.life -= p.decay * k;
        }
        self.particles.retain(|p| p.life > 0.0);
        for p in &mut self.popups {
            p.pos.y -= 0.8 * k;
            p.life -= 0.012 * k;
        }
        self.popups.retain(|p| p.life > 0.0);
    }

    pub fn draw(&self, text_color: Color, font_size: f32) {
        for p in &self.particles {
            let c = Color {
                a: p.life,
                ..p.color
            };
            draw_rectangle(
                p.pos.x - p.size / 2.0,
                p.pos.y - p.size / 2.0,
                p.size,
                p.size,
                c,
            );
        }
        for p in &self.popups {
            let dim = measure_text(&p.text, None, font_size as u16, 1.0);
            let c = Color {
                a: p.life.min(1.0),
                ..text_color
            };
            draw_text(&p.text, p.pos.x - dim.width / 2.0, p.pos.y, font_size, c);
        }
    }

    pub fn is_empty(&self) -> bool {
        self.particles.is_empty() && self.popups.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn particles_die_out() {
        let mut e = Effects::default();
        e.burst(Vec2::ZERO, WHITE);
        e.popup(Vec2::ZERO, "+80".into());
        assert!(!e.is_empty());
        for _ in 0..200 {
            e.update(1.0 / 60.0);
        }
        assert!(e.is_empty());
    }
}
