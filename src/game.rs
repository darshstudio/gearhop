use macroquad::prelude::*;

use gear_hop::ui::button;
use crate::screen::mainmenu;

#[allow(dead_code)]
pub enum GameState {
    Playing,
    Paused,
    MainMenu,
}

#[allow(dead_code)]
pub struct Game {
    version: f32,
    game_state: GameState,
}

#[allow(dead_code)]
impl Game {
    pub fn new(version: f32, game_state: GameState) -> Self {
        Self {
            version,
            game_state,
        }
    }

    pub async fn run(&mut self) {
        let menu_background = load_texture("assets/background/bg_menu.png").await.unwrap();
        let play_button = button::Button::new(
            "assets/buttons/play.png",
            "assets/buttons/play_pressed.png",
            screen_width() / 4.0,
            screen_height() / 2.0,
            button::SelfAlign::MiddleCenter,
            1.0,
        )
        .await;



        let main_menu_screen = mainmenu::MainMenu::new(menu_background, play_button, self.version);

        loop {
            clear_background(BLACK);

            match self.game_state {
                GameState::MainMenu => {
                    main_menu_screen.draw();

                    if main_menu_screen.is_game_starting() {
                        self.game_state = GameState::Playing;
                    }
                }
                GameState::Playing => {
                    draw_text("Playing", 10.0, 10.0, 20.0, YELLOW);
                }
                GameState::Paused => {
                    draw_text("Paused", 10.0, 10.0, 20.0, YELLOW);
                }
            }

            next_frame().await
        }
    }
}
