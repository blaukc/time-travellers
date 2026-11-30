use crate::models::{
    level::LevelState,
    state::{GameState, Screen, State},
};

use macroquad::prelude::*;

mod buttons;

fn toggle_pause(game_state: &mut GameState) {
    if is_key_pressed(KeyCode::Escape) {
        game_state.level.state = match game_state.level.state {
            LevelState::Playing => LevelState::Paused,
            LevelState::Paused => LevelState::Playing,
            LevelState::Completed => LevelState::Completed,
        };
    }
}

pub fn update_pause_menu(state: &mut State) {
    let game_state = &mut state.game;
    toggle_pause(game_state);

    if game_state.level.state != LevelState::Paused {
        return;
    }

    if buttons::back_button().clicked() {
        game_state.reset();
        state.screen = Screen::Menu;
    }
}

pub fn draw_pause_menu(state: &State) {
    let game_state = &state.game;

    if game_state.level.state != LevelState::Paused {
        return;
    }

    buttons::draw_pause_menu();
}
