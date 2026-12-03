use gear_hop::ui::button::Button;
use macroquad::{
    color::{WHITE, YELLOW}, math::vec2, text::{TextParams, draw_text_ex}, texture::{DrawTextureParams, Texture2D, draw_texture_ex}, window::{screen_height, screen_width},
};

pub struct MainMenu {
    background: Texture2D,
    play_button: Button,
    game_version: &'static str,
}

impl MainMenu {
    pub fn new(background: Texture2D, play_button: Button, game_version: &'static str) -> Self {
        Self {
            background,
            play_button,
            game_version
        }
    }

    pub fn is_game_starting(&self) -> bool {
        self.play_button.is_clicked()
    }

    pub fn draw(&self) {
        let scale_x = screen_width() / self.background.width();
        let scale_y = screen_height() / self.background.height();
        let scale = scale_x.max(scale_y);
        let real_width = self.background.width() * scale;
        let real_height = self.background.height() * scale;
        let x_axis = (screen_width() - real_width) * 0.5;
        let y_axis = (screen_height() - real_height) * 0.5;

        draw_texture_ex(
            &self.background,
            x_axis,
            y_axis,
            WHITE,
            DrawTextureParams {
                dest_size: Some(vec2(real_width, real_height)),
                ..Default::default()
            },
        );

        draw_text_ex(
            format!("v{}", self.game_version),
            15.0,
            20.0,
            TextParams {
                color: YELLOW,
                ..Default::default()
            }
        );

        self.play_button.draw();
    }
}
