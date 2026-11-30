use macroquad::prelude::*;

use crate::screens::common::button::Button;

const LABEL: &str = "Play";
const WIDTH: f32 = 220.0;
const HEIGHT: f32 = 50.0;

pub fn play_button() -> Button {
    Button::new(
        LABEL,
        Rect::new(
            (screen_width() - WIDTH) / 2.0,
            screen_height() / 2.0,
            WIDTH,
            HEIGHT,
        ),
    )
}
