use crate::constants::{CAMERA_TILT_DEGREES, PIXELS_PER_TILE};
use crate::models::state::State;
use crate::models::state::{GameState, GameStatus};

use macroquad::prelude::*;

mod watch;

pub fn update_game(state: &mut State) {
    let game_state = &mut state.game;
    if game_state.status != GameStatus::Playing {
        return;
    }

    let dt = get_frame_time().min(0.05);
    game_state.change_world();
    game_state.step_physics(dt);
    game_state.check_end_transition();
}

pub fn draw_game(state: &State) {
    let game_state = &state.game;

    let player = &game_state.player;
    let current_world = GameState::get_world(&game_state.worlds, &game_state.current_world_name);
    let coords = player.coords(current_world);

    let game_width = screen_width() - watch::WATCH_WIDTH;
    let game_height = screen_height();

    let camera = Camera2D {
        target: coords.to_mq(),
        zoom: vec2(
            2.0 * PIXELS_PER_TILE / game_width,
            2.0 * PIXELS_PER_TILE / game_height,
        ),
        rotation: CAMERA_TILT_DEGREES,
        viewport: Some((0, 0, game_width as i32, game_height as i32)),
        ..Default::default()
    };

    clear_background(DARKGRAY);
    set_camera(&camera);
    game_state.level.draw_world(&game_state.current_world_name);
    player.draw_at(coords);
    set_default_camera();

    watch::draw_watch(game_state);
}
