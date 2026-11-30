use crate::models::{level::LevelState, state::State, traits::Drawable};

use macroquad::prelude::*;

pub fn update_game(state: &mut State) {
    let game_state = &mut state.game;
    if game_state.level.state != LevelState::Playing {
        return;
    }

    let dt = get_frame_time();
    let player = &mut game_state.player;
    player.update(&game_state.level.tiles, dt);

    if player.coords() == game_state.level.end_coords {
        game_state.level.state = LevelState::Completed;
    }
}

pub fn draw_game(state: &State) {
    let game_state = &state.game;

    let player = &game_state.player;
    let camera = Camera2D {
        target: player.coords(),
        zoom: vec2(2.0 * 64.0 / screen_width(), 2.0 * 64.0 / screen_height()),
        rotation: -5.0,
        ..Default::default()
    };

    clear_background(DARKGRAY);
    set_camera(&camera);
    game_state.level.draw();
    player.draw();
    set_default_camera();
}
