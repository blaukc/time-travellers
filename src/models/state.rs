use std::collections::HashMap;

use rapier2d::math::Vector;
use rapier2d::pipeline::PhysicsWorld;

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
    pub async fn new() -> Self {
        Self {
            screen: Screen::Menu,
            game: GameState::new().await,
        }
    }
}

pub struct GameState {
    pub level: Level,
    pub player: Player,
    pub worlds: HashMap<String, PhysicsWorld>,
}

impl GameState {
    pub async fn new() -> Self {
        let mut state = Self {
            level: Level::new("test").await,
            player: Player::new().await,
            worlds: HashMap::new(),
        };
        state.reset_world();
        state
    }

    fn reset_world(&mut self) {
        self.worlds.clear();
        self.level.init_physics_world(&mut self.worlds);
        self.player.init_physics_world(&mut self.world);
        self.player
            .set_coords(self.level.start_coords, &mut self.world);
    }

    pub fn reset(&mut self) {
        self.level.reset();
        self.reset_world();
    }

    pub fn next_level(&mut self) {
        self.reset();
    }
}

fn new_world() -> PhysicsWorld {
    let mut world = PhysicsWorld::new();
    world.gravity = Vector::ZERO;
    world
}
