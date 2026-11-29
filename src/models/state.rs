use crate::models::entity::*;
use crate::models::level::*;

pub enum Screen {
    Menu,
    Game,
}

pub struct State {
    pub screen: Screen,
    pub game: GameState,
}

impl State {
    pub fn new() -> Self {
        Self {
            screen: Screen::Game,
            game: GameState::new(),
        }
    }
}

pub struct GameState {
    pub level: Level,
    pub player: Player,
}

impl GameState {
    pub fn new() -> Self {
        let level = Level::new();
        let (initial_x, initial_y) = level.starting_coords;
        let mut player = Player::new();
        player.set_coords(initial_x, initial_y);
        Self { level, player }
    }
}
