use super::{game::Game, input::Pointer, layout::Layout, storage::Stats, theme::*, widgets::*};
use macroquad::prelude::*;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Screen {
    Home,
    Playing,
    GameOver { record: bool },
    Stats,
    About,
}

/// Screen state machine: Home / Playing / GameOver / Stats / About.
pub struct App {
    screen: Screen,
    game: Game,
    stats: Stats,
    ptr: Pointer,
    fonts: Fonts,
    games_started: u64,
}

const ABOUT: [&str; 4] = [
    "COD'BLAST is inspired by Block Blast. Drag the three pieces onto the 8x8 grid and complete rows and columns to clear them.",
    "Scoring: 80 points per line, +50 for each extra line cleared at once. Clear lines on consecutive turns to build a streak that multiplies your points.",
    "The game ends when none of your remaining pieces fits anywhere.",
    "Originally a JavaScript school project by Emery, Maxime and Esteban, rewritten in Rust. Open source (MIT): github.com/maximemlly/codblast-rs",
];

impl App {
    pub fn new() -> Self {
        Self {
            screen: Screen::Home,
            game: Game::new(Self::seed(0)),
            stats: Stats::load(),
            ptr: Pointer::default(),
            fonts: Fonts::load(),
            games_started: 0,
        }
    }

    fn seed(n: u64) -> u64 {
        (macroquad::miniquad::date::now() * 1000.0) as u64 ^ n.wrapping_mul(0x9E37_79B9_7F4A_7C15)
    }

    fn new_game(&mut self) {
        self.games_started += 1;
        self.game = Game::new(Self::seed(self.games_started));
        self.screen = Screen::Playing;
    }

    /// One frame: input, logic, drawing.
    pub fn frame(&mut self) {
        self.ptr.update();
        clear_background(BG);
        match self.screen {
            Screen::Home => self.home(),
            Screen::Playing | Screen::GameOver { .. } => self.play(),
            Screen::Stats => self.stats_screen(),
            Screen::About => self.about(),
        }
    }

    fn column(&self) -> (f32, f32, f32) {
        let (sw, sh) = (screen_width(), screen_height());
        let unit = (sh / 14.0).min(sw / 8.0).min(64.0);
        (sw / 2.0, unit, (sw * 0.8).min(unit * 7.0))
    }

    fn home(&mut self) {
        let (cx, u, w) = self.column();
        let sh = screen_height();
        let y0 = sh * 0.22;
        text_centered(&self.fonts.body, "Welcome to", cx, y0, u * 0.8, TEXT);
        glow_title(
            &self.fonts.title,
            "COD'BLAST",
            cx,
            y0 + u * 1.5,
            (screen_width() / 7.5).min(u * 1.9),
        );
        text_centered(
            &self.fonts.body,
            "RS  -  rewritten in Rust",
            cx,
            y0 + u * 2.4,
            u * 0.55,
            TEXT_DIM,
        );
        let hi = format!("Current Highscore: {}", self.stats.high_score);
        text_centered(&self.fonts.body, &hi, cx, y0 + u * 3.6, u * 0.7, TEXT);
        let btn = |i: f32| Rect::new(cx - w / 2.0, y0 + u * (4.6 + i * 1.4), w, u * 1.1);
        if button(&self.fonts, &self.ptr, btn(0.0), "START GAME", true) {
            self.new_game();
        }
        if button(&self.fonts, &self.ptr, btn(1.0), "YOUR STATS", false) {
            self.screen = Screen::Stats;
        }
        if button(&self.fonts, &self.ptr, btn(2.0), "ABOUT", false) {
            self.screen = Screen::About;
        }
    }

    fn back_button(&mut self) {
        let (cx, u, w) = self.column();
        let r = Rect::new(cx - w / 2.0, screen_height() - u * 2.0, w, u * 1.1);
        if button(&self.fonts, &self.ptr, r, "BACK", false) {
            self.screen = Screen::Home;
        }
    }

    fn stats_screen(&mut self) {
        let (cx, u, _) = self.column();
        let y0 = screen_height() * 0.2;
        glow_title(&self.fonts.title, "YOUR STATS", cx, y0, u * 1.2);
        let rows = [
            ("High score", self.stats.high_score),
            ("Games played", self.stats.games_played),
        ];
        for (i, (label, v)) in rows.iter().enumerate() {
            let y = y0 + u * (2.2 + i as f32 * 2.0);
            text_centered(&self.fonts.body, label, cx, y, u * 0.7, TEXT_DIM);
            text_centered(
                &self.fonts.title,
                &v.to_string(),
                cx,
                y + u * 1.0,
                u * 1.0,
                TEXT,
            );
        }
        self.back_button();
    }

    fn about(&mut self) {
        let (cx, u, w) = self.column();
        let y0 = screen_height() * 0.14;
        glow_title(&self.fonts.title, "ABOUT", cx, y0, u * 1.2);
        let mut y = y0 + u * 1.6;
        let col_w = (screen_width() * 0.9).min(u * 12.0).max(w);
        for para in ABOUT {
            for line in wrap(&self.fonts.body, para, u * 0.5, col_w) {
                text_centered(&self.fonts.body, &line, cx, y, u * 0.5, TEXT);
                y += u * 0.7;
            }
            y += u * 0.5;
        }
        self.back_button();
    }

    fn play(&mut self) {
        let layout = Layout::new(screen_width(), screen_height());
        if self.game.update(&self.ptr).is_some() && self.game.state.game_over {
            let record = self.stats.record_game(self.game.state.score);
            self.screen = Screen::GameOver { record };
        }
        self.game.draw(&self.fonts, self.stats.high_score);
        let (menu, new) = layout.header_buttons();
        if let Screen::GameOver { record } = self.screen {
            self.game_over_overlay(record);
        } else {
            if button(&self.fonts, &self.ptr, menu, "MENU", false) {
                self.screen = Screen::Home;
            }
            if button(&self.fonts, &self.ptr, new, "NEW", false) {
                self.new_game();
            }
        }
    }

    fn game_over_overlay(&mut self, record: bool) {
        let (cx, u, w) = self.column();
        let sh = screen_height();
        draw_rectangle(
            0.0,
            0.0,
            screen_width(),
            sh,
            Color::new(0.05, 0.03, 0.02, 0.82),
        );
        let y0 = sh * 0.28;
        glow_title(
            &self.fonts.title,
            "GAME OVER",
            cx,
            y0,
            (screen_width() / 8.0).min(u * 1.8),
        );
        let score = format!("Score: {}", self.game.state.score);
        text_centered(&self.fonts.body, &score, cx, y0 + u * 1.6, u * 0.9, TEXT);
        if record {
            text_centered(
                &self.fonts.title,
                "NEW HIGH SCORE!",
                cx,
                y0 + u * 2.7,
                u * 0.7,
                ACCENT,
            );
        }
        let btn = |i: f32| Rect::new(cx - w / 2.0, y0 + u * (3.6 + i * 1.4), w, u * 1.1);
        if button(&self.fonts, &self.ptr, btn(0.0), "PLAY AGAIN", true) {
            self.new_game();
        }
        if button(&self.fonts, &self.ptr, btn(1.0), "MENU", false) {
            self.screen = Screen::Home;
        }
    }
}

impl Default for App {
    fn default() -> Self {
        Self::new()
    }
}
