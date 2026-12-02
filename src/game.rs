use macroquad::prelude::*;

use crate::ui::button;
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

    pub async fn run(&self) {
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



        let main_menu_screen = mainmenu::MainMenu::new(menu_background, play_button);

        // let scale_x = screen_width() / menu_background.width();
        // let scale_y = screen_height() / menu_background.height();
        // let scale = scale_x.max(scale_y);
        // let draw_w = menu_background.width() * scale;
        // let draw_h = menu_background.height() * scale;
        // let x = (screen_width() - draw_w) * 0.5;
        // let y = (screen_height() - draw_h) - 0.5;


        loop {
            clear_background(BLACK);

            match self.game_state {
                GameState::MainMenu => {

                    main_menu_screen.draw();
                    // self.main_menu().await;

                    // draw_texture_ex(
                    //     &menu_background,
                    //     x,
                    //     y,
                    //     WHITE,
                    //     DrawTextureParams {
                    //         dest_size: Some(vec2(draw_w, draw_h)),
                    //         ..Default::default()
                    //     },
                    // );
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
