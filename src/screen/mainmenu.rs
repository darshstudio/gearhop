use crate::ui::button::Button;
use macroquad::{
    color::WHITE,
    math::vec2,
    texture::{DrawTextureParams, Texture2D, draw_texture_ex},
    window::{screen_height, screen_width},
};

pub struct MainMenu {
    background: Texture2D,
    play_button: Button,
}

impl MainMenu {
    pub fn new(background: Texture2D, play_button: Button) -> Self {
        Self {
            background,
            play_button,
        }
    }

    // pub fn update(&self) {
    //     //
    // }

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

        self.play_button.draw();
    }
}
