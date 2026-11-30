use macroquad::prelude::*;

#[derive(Clone, Copy)]
pub struct Title {
    text: &'static str,
    size: u16,
}

impl Title {
    pub fn new(text: &'static str, size: u16) -> Self {
        Self { text, size }
    }

    pub fn text(&self) -> &'static str {
        self.text
    }

    pub fn draw_centered(&self, y: f32) {
        let text = self.text();
        let metrics = measure_text(text, None, self.size, 1.0);
        draw_text(
            text,
            (screen_width() - metrics.width) / 2.0,
            y,
            self.size as f32,
            WHITE,
        );
    }
}
