use macroquad::prelude::*;

mod constants;
mod models;
mod screens;

#[macroquad::main("Time Travellers")]
async fn main() {
    let mut game_state = models::state::State::new();

    loop {
        match game_state.screen {
            models::state::Screen::Menu => {
                screens::menu_screen::handle(&mut game_state);
            }
            models::state::Screen::Game => {
                screens::game_screen::handle(&mut game_state);
            }
        }

        next_frame().await
    }
}
