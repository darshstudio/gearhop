use macroquad::{
    color::WHITE,
    input::{MouseButton, is_mouse_button_down, mouse_position},
    math::{Rect, vec2},
    texture::{DrawTextureParams, Texture2D, draw_texture_ex, load_texture},
};

#[allow(dead_code)]
pub enum SelfAlign {
    TopLeft,
    TopCenter,
    TopRight,
    MiddleLeft,
    MiddleCenter,
    MiddleRight,
    BottomLeft,
    BottomCenter,
    BottomRight,
}

pub struct Button {
    texture: Texture2D,
    texture_clicked: Texture2D,
    position_x: f32,
    position_y: f32,
    self_align: SelfAlign,
    scale: f32,
}

impl Button {
    pub async fn new(
        texture_path: &str,
        texture_clicked_path: &str,
        position_x: f32,
        position_y: f32,
        self_align: SelfAlign,
        scale: f32,
    ) -> Self {
        let texture = load_texture(&texture_path).await.unwrap();
        let texture_clicked = load_texture(&texture_clicked_path).await.unwrap();
        Self {
            texture,
            texture_clicked,
            position_x,
            position_y,
            self_align,
            scale,
        }
    }

    pub fn draw(&self) {
        let (x_axis, y_axis) = self.set_align();

        let texture = if !self.is_clicked() {
            &self.texture
        } else {
            &self.texture_clicked
        };

        draw_texture_ex(
            texture,
            x_axis,
            y_axis,
            WHITE,
            DrawTextureParams {
                dest_size: Some(vec2(
                    self.texture.width() * self.scale,
                    self.texture.height() * self.scale,
                )),
                ..Default::default()
            },
        );
    }

    fn is_clicked(&self) -> bool {
        let button_rect = Rect::new(
            self.position_x,
            self.position_y,
            self.texture.width(),
            self.texture.height(),
        );
        let (mouse_x, mouse_y) = mouse_position();

        is_mouse_button_down(MouseButton::Left) && button_rect.contains(vec2(mouse_x, mouse_y))
    }

    fn set_align(&self) -> (f32, f32) {
        let real_width = self.texture.width() * self.scale;
        let real_height = self.texture.height() * self.scale;

        match self.self_align {
            SelfAlign::TopLeft => (self.position_x * 1.0, self.position_y * 1.0),
            SelfAlign::TopCenter => (self.position_x - (real_width / 2.0), self.position_y * 1.0),
            SelfAlign::TopRight => (self.position_x - real_width, self.position_y * 1.0),
            SelfAlign::MiddleLeft => (self.position_x * 1.0, self.position_y - (real_height / 2.0)),
            SelfAlign::MiddleCenter => (
                self.position_x - (real_width / 2.0),
                self.position_y - (real_height / 2.0),
            ),
            SelfAlign::MiddleRight => (
                self.position_x - real_width,
                self.position_y - (real_height / 2.0),
            ),
            SelfAlign::BottomLeft => (self.position_x * 1.0, self.position_y - real_height),
            SelfAlign::BottomCenter => (
                self.position_x - (real_width / 2.0),
                self.position_y - real_height,
            ),
            SelfAlign::BottomRight => (self.position_x - real_width, self.position_y - real_height),
        }
    }
}
