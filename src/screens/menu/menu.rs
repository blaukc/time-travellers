use macroquad::prelude::*;

use crate::models::state::{Screen, State};

mod button;
mod text;

pub fn update_menu(state: &mut State) {
    if button::clicked() || is_key_pressed(KeyCode::Space) {
        state.screen = Screen::Game;
    }
}

pub fn draw_menu(_state: &State) {
    clear_background(DARKGRAY);

    text::draw_title();
    button::draw();
}
