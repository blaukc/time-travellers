use crate::models::state::State;

mod menu;

fn update(state: &mut State) {
    menu::update_menu(state);
}

fn draw(state: &State) {
    menu::draw_menu(state);
}

pub fn handle(state: &mut State) {
    update(state);
    draw(state);
}
