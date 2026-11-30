use crate::constants::{CAMERA_TILT_DEGREES, END_TOLERANCE, PIXELS_PER_TILE};
use crate::models::{level::LevelState, state::State, traits::Drawable};

use macroquad::prelude::*;

pub fn update_game(state: &mut State) {
    let game_state = &mut state.game;
    if game_state.level.state != LevelState::Playing {
        return;
    }

    let dt = get_frame_time().min(0.05);
    game_state.world.integration_parameters.dt = dt;

    game_state.player.update(&mut game_state.world);
    game_state.world.step();

    let coords = game_state.player.coords(&game_state.world);
    if (coords - game_state.level.end_coords).length() <= END_TOLERANCE {
        game_state.level.state = LevelState::Completed;
    }
}

pub fn draw_game(state: &State) {
    let game_state = &state.game;

    let player = &game_state.player;
    let coords = player.coords(&game_state.world);
    let mut camera = Camera2D {
        target: coords.to_mq(),
        zoom: vec2(
            2.0 * PIXELS_PER_TILE / screen_width(),
            2.0 * PIXELS_PER_TILE / screen_height(),
        ),
        rotation: CAMERA_TILT_DEGREES,
        ..Default::default()
    };

    clear_background(DARKGRAY);
    set_camera(&camera);
    game_state.level.draw();

    // Draw the player with no rotation, so the sprite stays upright.
    camera.rotation = 0.0;
    set_camera(&camera);
    player.draw_at(coords);
    set_default_camera();
}
