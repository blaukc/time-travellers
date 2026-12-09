use macroquad::prelude::*;
use rapier2d::pipeline::PhysicsWorld;

use crate::constants::END_TOLERANCE;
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

#[derive(PartialEq, Eq, Clone, Copy, Debug)]
pub enum GameStatus {
    Playing,
    Paused,
    Completed,
}

pub struct GameState {
    pub level: Level,
    pub status: GameStatus,
    pub player: Player,
    pub worlds: Vec<(String, PhysicsWorld)>,
    pub current_world: String,
}

impl GameState {
    pub async fn new() -> Self {
        let level = Level::new("test").await;
        let (current_world, _) = level.get_start_coords();

        let mut state = Self {
            level,
            status: GameStatus::Playing,
            player: Player::new().await,
            worlds: Vec::new(),
            current_world,
        };
        state.reset_world();
        state
    }

    pub fn get_world<'a>(
        worlds: &'a [(String, PhysicsWorld)],
        world_name: &str,
    ) -> &'a PhysicsWorld {
        worlds
            .iter()
            .find(|(name, _)| name == world_name)
            .map(|(_, world)| world)
            .unwrap_or_else(|| panic!("World {world_name} not found."))
    }

    fn get_world_mut<'a>(
        worlds: &'a mut [(String, PhysicsWorld)],
        world_name: &str,
    ) -> &'a mut PhysicsWorld {
        worlds
            .iter_mut()
            .find(|(name, _)| name == world_name)
            .map(|(_, world)| world)
            .unwrap_or_else(|| panic!("World {world_name} not found."))
    }

    pub fn step_physics(&mut self, dt: f32) {
        let mut world = Self::get_world_mut(&mut self.worlds, &self.current_world);
        world.integration_parameters.dt = dt;

        self.player.update(&mut world);
        world.step();
    }

    pub fn change_world(&mut self) {
        if is_key_down(KeyCode::Key1) {}
    }

    pub fn check_end_transition(&mut self) {
        let world = Self::get_world_mut(&mut self.worlds, &self.current_world);
        let (end_world_name, end_pos) = self.level.get_end_coords();

        let coords = self.player.coords(world);
        if (coords - end_pos).length() <= END_TOLERANCE && self.current_world == end_world_name {
            self.status = GameStatus::Completed;
        }
    }

    fn reset_world(&mut self) {
        self.worlds.clear();
        self.level.init_level_physics(&mut self.worlds);

        let (world_name, start_pos) = self.level.get_start_coords();
        let mut start_world = Self::get_world_mut(&mut self.worlds, &world_name);
        self.player
            .init_world_physics_at(&mut start_world, start_pos);
    }

    pub fn reset(&mut self) {
        self.status = GameStatus::Playing;
        self.reset_world();
    }

    pub fn next_level(&mut self) {
        self.reset();
    }
}
