use crate::models::state::State;

mod game;
mod pause_menu;

fn update(state: &mut State) {
    game::update_game(state);
    pause_menu::update_pause_menu(state);
}

fn draw(state: &State) {
    game::draw_game(state);
    pause_menu::draw_pause_menu(state);
}

pub fn handle(state: &mut State) {
    update(state);
    draw(state);
}
