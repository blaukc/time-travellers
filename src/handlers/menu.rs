use macroquad::prelude::*;

use crate::models::state::{Screen::Game, State};

const TITLE: &str = "Game Title";
const PLAY: &str = "Play";

const BUTTON_WIDTH: f32 = 220.0;
const BUTTON_HEIGHT: f32 = 50.0;

fn title_y() -> f32 {
    screen_height() / 2.0 - 40.0
}

fn play_button_rect() -> Rect {
    Rect::new(
        (screen_width() - BUTTON_WIDTH) / 2.0,
        screen_height() / 2.0,
        BUTTON_WIDTH,
        BUTTON_HEIGHT,
    )
}

fn play_button_hovered() -> bool {
    let (mx, my) = mouse_position();
    play_button_rect().contains(vec2(mx, my))
}

fn draw_title() {
    let size = 64;
    let text = measure_text(TITLE, None, size, 1.0);
    draw_text(
        TITLE,
        (screen_width() - text.width) / 2.0,
        title_y(),
        size as f32,
        WHITE,
    );
}

fn draw_play_button(rect: Rect, hovered: bool) {
    let fill = if hovered { LIGHTGRAY } else { GRAY };
    draw_rectangle(rect.x, rect.y, rect.w, rect.h, fill);

    let size = 32;
    let text = measure_text(PLAY, None, size, 1.0);
    draw_text(
        PLAY,
        rect.x + (rect.w - text.width) / 2.0,
        rect.y + (rect.h + text.height - text.offset_y) / 2.0,
        size as f32,
        BLACK,
    );
}

fn draw() {
    clear_background(DARKGRAY);

    draw_title();

    let rect = play_button_rect();
    let hovered = play_button_hovered();

    draw_play_button(rect, hovered);
}

fn update(game_state: &mut State) {
    let clicked = play_button_hovered() && is_mouse_button_pressed(MouseButton::Left);
    let space = is_key_pressed(KeyCode::Space);

    if clicked || space {
        game_state.screen = Game;
    }
}

pub fn handle(game_state: &mut State) {
    update(game_state);
    draw();
}
