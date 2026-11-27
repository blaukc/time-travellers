use macroquad::prelude::*;

mod handlers;
mod models;

const INITIAL_STATE: models::game_state::State = models::game_state::State::Game;

#[macroquad::main("Time Travellers")]
async fn main() {
    let mut game_state = models::game_state::GameState {
        state: INITIAL_STATE,
    };

    loop {
        match game_state.state {
            models::game_state::State::Menu => {
                handlers::menu::handle(&mut game_state);
            }
            models::game_state::State::Game => {
                handlers::game::handle(&mut game_state);
            }
        }

        next_frame().await
    }
}
