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
            screen: Screen::Menu,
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
        let mut player = Player::new();
        player.set_coords(level.start_coords);
        Self { level, player }
    }

    fn reset_player(&mut self) {
        self.player.set_coords(self.level.start_coords);
    }

    pub fn reset(&mut self) {
        self.level.state = LevelState::Playing;
        self.reset_player();
    }

    pub fn next_level(&mut self) {
        // TODO: load the next level. Until then, restart the current level.
        self.reset();
    }
}
