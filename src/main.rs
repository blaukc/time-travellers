use macroquad::prelude::*;

mod constants;
mod handlers;
mod models;

#[macroquad::main("Time Travellers")]
async fn main() {
    let mut game_state = models::state::State::new();

    loop {
        match game_state.screen {
            models::state::Screen::Menu => {
                handlers::menu::handle(&mut game_state);
            }
            models::state::Screen::Game => {
                handlers::game::handle(&mut game_state);
            }
        }

        next_frame().await
    }
}
