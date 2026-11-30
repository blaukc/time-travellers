use macroquad::prelude::*;

const TITLE: &str = "Game Title";

pub fn draw_title() {
    let size = 64;
    let text = measure_text(TITLE, None, size, 1.0);
    draw_text(
        TITLE,
        (screen_width() - text.width) / 2.0,
        screen_height() / 2.0 - 40.0,
        size as f32,
        WHITE,
    );
}
