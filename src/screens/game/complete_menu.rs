use macroquad::prelude::*;

use crate::models::{
    level::LevelState,
    state::{Screen, State},
};

mod buttons;

pub fn update_complete_menu(state: &mut State) {
    if state.game.level.state != LevelState::Completed {
        return;
    }

    if buttons::main_menu_button().clicked() || is_key_pressed(KeyCode::Escape) {
        state.game.reset();
        state.screen = Screen::Menu;
    } else if buttons::next_level_button().clicked() || is_key_pressed(KeyCode::Space) {
        state.game.next_level();
    }
}

pub fn draw_complete_menu(state: &State) {
    if state.game.level.state != LevelState::Completed {
        return;
    }

    buttons::draw_complete_menu();
}
