use codblast_rs::ui::game::Game;
use macroquad::prelude::*;

fn window_conf() -> Conf {
    Conf {
        window_title: "COD'BLAST RS".to_owned(),
        window_width: 520,
        window_height: 820,
        high_dpi: true,
        ..Default::default()
    }
}

#[macroquad::main(window_conf)]
async fn main() {
    let seed = macroquad::miniquad::date::now() as u64;
    let mut game = Game::new(seed);
    loop {
        game.update();
        game.draw();
        if game.state.game_over && is_mouse_button_pressed(MouseButton::Left) {
            game = Game::new(seed ^ (get_time() * 1e6) as u64);
        }
        next_frame().await;
    }
}
