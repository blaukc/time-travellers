use macroquad::prelude::*;

use crate::models::{state::State, traits::Drawable};

fn update(game_state: &mut State) {
    let dt = get_frame_time();
    game_state
        .game
        .player
        .update(&game_state.game.level.tiles, dt)
}

fn draw(game_state: &State) {
    let player = &game_state.game.player;
    let camera = Camera2D {
        target: player.position(),
        zoom: vec2(2.0 * 64.0 / screen_width(), 2.0 * 64.0 / screen_height()),
        ..Default::default()
    };

    clear_background(DARKGRAY);
    set_camera(&camera);
    game_state.game.level.draw();
    player.draw();
    set_default_camera();
}

pub fn handle(game_state: &mut State) {
    update(game_state);
    draw(game_state);
}
