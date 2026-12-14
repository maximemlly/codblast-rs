use codblast_rs::ui::app::App;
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
    let mut app = App::new();
    loop {
        app.frame();
        next_frame().await;
    }
}
