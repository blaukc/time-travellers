use crate::constants::PIXELS_PER_TILE;
use crate::models::state::GameState;
use crate::models::vec2f::Vec2f;

use macroquad::prelude::*;

pub const WATCH_WIDTH: f32 = 320.0;
const WATCH_FACE_RADIUS: f32 = 120.0;
const WATCH_FACE_DIAMETER: f32 = WATCH_FACE_RADIUS * 2.0;
const WATCH_FACE_MARGIN: f32 = 55.0;
const WATCH_BG: Color = Color::new(0.06, 0.07, 0.09, 1.0);
const MAX_TIMELINES: usize = 3;

fn draw_watch_background(watch_panel_x: f32) {
    let panel_height = screen_height();
    draw_rectangle(watch_panel_x, 0.0, WATCH_WIDTH, panel_height, WATCH_BG);
}

fn draw_watch_face(
    game_state: &GameState,
    player_coords: Vec2f,
    name: &str,
    is_current: bool,
    center_x: f32,
    center_y: f32,
) {
    let size = WATCH_FACE_DIAMETER;
    let left = center_x - WATCH_FACE_RADIUS;
    let top = center_y - WATCH_FACE_RADIUS;

    if is_current {
        // Greyed out: this is the timeline we are already in.
        draw_circle(
            center_x,
            center_y,
            WATCH_FACE_RADIUS,
            Color::new(0.18, 0.18, 0.2, 1.0),
        );
        draw_circle_lines(
            center_x,
            center_y,
            WATCH_FACE_RADIUS,
            2.0,
            Color::new(0.4, 0.4, 0.43, 1.0),
        );
        return;
    }

    let camera = Camera2D {
        target: player_coords.to_mq(),
        zoom: vec2(2.0 * PIXELS_PER_TILE / size, 2.0 * PIXELS_PER_TILE / size),
        viewport: Some((
            left as i32,
            (screen_height() - top - size) as i32,
            size as i32,
            size as i32,
        )),
        ..Default::default()
    };

    set_camera(&camera);
    game_state.level.draw_world(name);
    game_state.player.draw_at(player_coords);
    set_default_camera();

    // Cover the square corners so the face reads as a circle.
    let corner_thickness = WATCH_FACE_RADIUS * (std::f32::consts::SQRT_2 - 1.0);
    draw_arc(
        center_x,
        center_y,
        96,
        WATCH_FACE_RADIUS,
        0.0,
        corner_thickness,
        360.0,
        WATCH_BG,
    );
    draw_circle_lines(center_x, center_y, WATCH_FACE_RADIUS, 2.0, GRAY);
}

fn draw_watch_text(name: &str, is_current: bool, center_x: f32, center_y: f32) {
    let label = if is_current {
        format!("Timeline {name} (here)")
    } else {
        format!("Timeline {name}")
    };
    let color = if is_current { LIGHTGRAY } else { GRAY };
    let text_size = 16;
    let text = measure_text(&label, None, text_size, 1.0);
    draw_text(
        &label,
        center_x - text.width / 2.0,
        center_y - WATCH_FACE_RADIUS - 6.0,
        text_size as f32,
        color,
    );
}

pub fn draw_watch(game_state: &GameState) {
    let watch_panel_x = screen_width() - WATCH_WIDTH;
    draw_watch_background(watch_panel_x);

    let count = game_state.world_names.len().min(MAX_TIMELINES);
    let countf = count as f32;
    if count == 0 {
        return;
    }

    let center_x = watch_panel_x + WATCH_WIDTH / 2.0;
    let total_watch_face_height = WATCH_FACE_DIAMETER * countf + WATCH_FACE_MARGIN * (countf - 1.0);
    let first_watch_face_y = screen_height() / 2.0 - total_watch_face_height / 2.0;

    let current_world = GameState::get_world(&game_state.worlds, &game_state.current_world_name);
    let player_coords = game_state.player.coords(current_world);

    for i in 0..count {
        let name = &game_state.world_names[i];
        let center_y = first_watch_face_y
            + WATCH_FACE_RADIUS
            + (WATCH_FACE_DIAMETER + WATCH_FACE_MARGIN) * i as f32;
        let is_current = name == &game_state.current_world_name;

        draw_watch_face(
            game_state,
            player_coords,
            name,
            is_current,
            center_x,
            center_y,
        );

        draw_watch_text(name, is_current, center_x, center_y);
    }
}
