use macroquad::prelude::*;

use crate::screens::common::{button::Button, overlay::Overlay, text::Title};

const PAUSE_LABEL: &str = "Paused";
const BACK_LABEL: &str = "Back to Main Menu";
const BACK_WIDTH: f32 = 300.0;
const BACK_HEIGHT: f32 = 60.0;
const OVERLAY_ALPHA: f32 = 0.6;

pub fn overlay() -> Overlay {
    Overlay::new(OVERLAY_ALPHA)
}

pub fn pause_title() -> Title {
    Title::new(PAUSE_LABEL, 48)
}

pub fn back_button() -> Button {
    Button::new(
        BACK_LABEL,
        Rect::new(
            (screen_width() - BACK_WIDTH) / 2.0,
            screen_height() / 2.0 + 20.0,
            BACK_WIDTH,
            BACK_HEIGHT,
        ),
    )
}

pub fn draw_pause_menu() {
    overlay().draw();

    pause_title().draw_centered(screen_height() / 2.0 - 40.0);
    back_button().draw();
}
