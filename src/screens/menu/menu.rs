use macroquad::prelude::*;

use crate::models::state::{Screen, State};

mod button;
mod text;

pub fn update_menu(state: &mut State) {
    if button::play_button().clicked() || is_key_pressed(KeyCode::Space) {
        state.screen = Screen::Game;
    }
}

pub fn draw_menu(_state: &State) {
    clear_background(DARKGRAY);

    text::title().draw_centered(screen_height() / 2.0 - 40.0);
    button::play_button().draw();
}
