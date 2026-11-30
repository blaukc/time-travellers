use macroquad::prelude::*;

use crate::models::state::{Screen, State};

mod button;
mod text;

fn update(state: &mut State) {
    if button::clicked() || is_key_pressed(KeyCode::Space) {
        state.screen = Screen::Game;
    }
}

fn draw() {
    clear_background(DARKGRAY);

    text::draw_title();
    button::draw();
}

pub fn handle(state: &mut State) {
    update(state);
    draw();
}
