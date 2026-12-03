use macroquad::{
    color::WHITE,
    input::{is_mouse_button_down, is_mouse_button_released, mouse_position, MouseButton},
    math::{vec2, Rect},
    texture::{draw_texture_ex, load_texture, DrawTextureParams, Texture2D},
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
        let texture = load_texture(texture_path).await.unwrap();
        let texture_clicked = load_texture(texture_clicked_path).await.unwrap();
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
        let rect = self.get_rect();

        let texture = if self.is_pressed() {
            &self.texture_clicked
        } else {
            &self.texture
        };

        draw_texture_ex(
            texture,
            rect.x,
            rect.y,
            WHITE,
            DrawTextureParams {
                dest_size: Some(vec2(rect.w, rect.h)),
                ..Default::default()
            },
        );
    }

    fn is_pressed(&self) -> bool {
        let (mouse_x, mouse_y) = mouse_position();
        is_mouse_button_down(MouseButton::Left) && self.get_rect().contains(vec2(mouse_x, mouse_y))
    }

    pub fn is_clicked(&self) -> bool {
        let (mouse_x, mouse_y) = mouse_position();
        is_mouse_button_released(MouseButton::Left)
            && self.get_rect().contains(vec2(mouse_x, mouse_y))
    }

    fn get_rect(&self) -> Rect {
        let real_width = self.texture.width() * self.scale;
        let real_height = self.texture.height() * self.scale;

        let (x, y) = match self.self_align {
            SelfAlign::TopLeft => (self.position_x, self.position_y),
            SelfAlign::TopCenter => (self.position_x - (real_width / 2.0), self.position_y),
            SelfAlign::TopRight => (self.position_x - real_width, self.position_y),
            SelfAlign::MiddleLeft => (self.position_x, self.position_y - (real_height / 2.0)),
            SelfAlign::MiddleCenter => (
                self.position_x - (real_width / 2.0),
                self.position_y - (real_height / 2.0),
            ),
            SelfAlign::MiddleRight => (
                self.position_x - real_width,
                self.position_y - (real_height / 2.0),
            ),
            SelfAlign::BottomLeft => (self.position_x, self.position_y - real_height),
            SelfAlign::BottomCenter => (
                self.position_x - (real_width / 2.0),
                self.position_y - real_height,
            ),
            SelfAlign::BottomRight => (self.position_x - real_width, self.position_y - real_height),
        };

        Rect::new(x, y, real_width, real_height)
    }
}
