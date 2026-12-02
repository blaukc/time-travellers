use macroquad::prelude::*;

mod constants;
mod models;
mod screens;

fn window_conf() -> Conf {
    Conf {
        window_title: "Time Travellers".to_owned(),
        window_width: 1600,
        window_height: 900,
        window_resizable: true,
        fullscreen: false,
        ..Default::default()
    }
}

#[macroquad::main(window_conf)]
async fn main() {
    let mut game_state = models::state::State::new().await;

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
