use macroquad::prelude::*;

#[derive(Clone, Copy)]
pub struct Overlay {
    color: Color,
}

impl Overlay {
    pub fn new(alpha: f32) -> Self {
        Self {
            color: Color::new(0.0, 0.0, 0.0, alpha),
        }
    }

    pub fn color(&self) -> Color {
        self.color
    }

    pub fn draw(&self) {
        draw_rectangle(
            0.0,
            0.0,
            screen_width(),
            screen_height(),
            self.color(),
        );
    }
}
