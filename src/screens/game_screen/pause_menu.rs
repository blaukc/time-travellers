use crate::models::state::{GameState, GameStatus, Screen, State};

use macroquad::prelude::*;

mod buttons;

fn toggle_pause(game_state: &mut GameState) {
    if is_key_pressed(KeyCode::Escape) {
        game_state.status = match game_state.status {
            GameStatus::Playing => GameStatus::Paused,
            GameStatus::Paused => GameStatus::Playing,
            GameStatus::Completed => GameStatus::Completed,
        };
    }
}

pub fn update_pause_menu(state: &mut State) {
    let game_state = &mut state.game;
    toggle_pause(game_state);

    if game_state.status != GameStatus::Paused {
        return;
    }

    if buttons::back_button().clicked() {
        game_state.reset();
        state.screen = Screen::Menu;
    }
}

pub fn draw_pause_menu(state: &State) {
    let game_state = &state.game;

    if game_state.status != GameStatus::Paused {
        return;
    }

    buttons::draw_pause_menu();
}
