mod ui;
mod game;
mod screen;

use macroquad::prelude::*;

fn window_conf() -> Conf {
    Conf{
        window_title: "GearHop".to_owned(),
        window_width: 540,
        window_height: 960,
        window_resizable: false,
        ..Default::default()
    }
}

#[macroquad::main(window_conf)]
async fn main() {

    let game = game::Game::new(1.0, game::GameState::MainMenu);
    game.run().await;
}
