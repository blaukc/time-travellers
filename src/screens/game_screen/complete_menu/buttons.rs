use macroquad::prelude::*;

use crate::screens::common::{button::Button, overlay::Overlay, text::Title};

const TITLE_LABEL: &str = "Level Completed";
const MAIN_MENU_LABEL: &str = "Main Menu";
const NEXT_LEVEL_LABEL: &str = "Next Level";

const BUTTON_WIDTH: f32 = 200.0;
const BUTTON_HEIGHT: f32 = 56.0;
const MARGIN: f32 = 24.0;
const GAP: f32 = 12.0;
const OVERLAY_ALPHA: f32 = 0.6;

pub fn overlay() -> Overlay {
    Overlay::new(OVERLAY_ALPHA)
}

pub fn title() -> Title {
    Title::new(TITLE_LABEL, 48)
}

fn next_level_rect() -> Rect {
    Rect::new(
        screen_width() - MARGIN - BUTTON_WIDTH,
        screen_height() - MARGIN - BUTTON_HEIGHT,
        BUTTON_WIDTH,
        BUTTON_HEIGHT,
    )
}

fn main_menu_rect() -> Rect {
    let next = next_level_rect();
    Rect::new(
        next.x - GAP - BUTTON_WIDTH,
        next.y,
        BUTTON_WIDTH,
        BUTTON_HEIGHT,
    )
}

pub fn main_menu_button() -> Button {
    Button::new(MAIN_MENU_LABEL, main_menu_rect())
}

pub fn next_level_button() -> Button {
    Button::new(NEXT_LEVEL_LABEL, next_level_rect())
}

pub fn draw_complete_menu() {
    overlay().draw();

    title().draw_centered(screen_height() / 2.0 - 40.0);
    main_menu_button().draw();
    next_level_button().draw();
}
