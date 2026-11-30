use macroquad::color::GRAY;
use macroquad::{color::WHITE, shapes::draw_rectangle};
use rapier2d::prelude::*;

use crate::models::traits::Drawable;
use crate::models::vec2f::{Vec2f, vec2f};

#[derive(PartialEq, Eq, Clone, Copy, Debug)]
pub enum LevelState {
    Playing,
    Paused,
    Completed,
}

pub struct Level {
    pub state: LevelState,
    pub start_coords: Vec2f,
    pub end_coords: Vec2f,
    pub tiles: Vec<Tile>,
}

impl Level {
    pub fn new() -> Self {
        Self {
            state: LevelState::Playing,
            start_coords: vec2f(-4.0, 0.0),
            end_coords: vec2f(4.0, 0.0),
            tiles: vec![
                Tile::new(-4.0, 0.0, TileKind::Floor),
                Tile::new(-3.0, 0.0, TileKind::Floor),
                Tile::new(-2.0, 0.0, TileKind::Floor),
                Tile::new(-1.0, -1.0, TileKind::Floor),
                Tile::new(-1.0, 0.0, TileKind::Floor),
                Tile::new(-1.0, 1.0, TileKind::Floor),
                Tile::new(0.0, -1.0, TileKind::Floor),
                Tile::new(0.0, 0.0, TileKind::Floor),
                Tile::new(0.0, 1.0, TileKind::Floor),
                Tile::new(1.0, -1.0, TileKind::Floor),
                Tile::new(1.0, 0.0, TileKind::Floor),
                Tile::new(1.0, 1.0, TileKind::Floor),
                Tile::new(2.0, 0.0, TileKind::Floor),
                Tile::new(3.0, 0.0, TileKind::Floor),
                Tile::new(4.0, 0.0, TileKind::Floor),
                Tile::new(-5.0, 0.0, TileKind::Wall),
                Tile::new(-5.0, -1.0, TileKind::Wall),
                Tile::new(-5.0, 0.0, TileKind::Wall),
                Tile::new(-4.0, -1.0, TileKind::Wall),
                Tile::new(-3.0, -1.0, TileKind::Wall),
                Tile::new(-2.0, -1.0, TileKind::Wall),
                Tile::new(-2.0, -2.0, TileKind::Wall),
                Tile::new(-1.0, -2.0, TileKind::Wall),
                Tile::new(0.0, -2.0, TileKind::Wall),
                Tile::new(1.0, -2.0, TileKind::Wall),
                Tile::new(2.0, -2.0, TileKind::Wall),
                Tile::new(2.0, -1.0, TileKind::Wall),
                Tile::new(3.0, -1.0, TileKind::Wall),
                Tile::new(4.0, -1.0, TileKind::Wall),
                Tile::new(5.0, -1.0, TileKind::Wall),
                Tile::new(5.0, 0.0, TileKind::Wall),
                Tile::new(5.0, 1.0, TileKind::Wall),
                Tile::new(4.0, 1.0, TileKind::Wall),
                Tile::new(3.0, 1.0, TileKind::Wall),
                Tile::new(2.0, 1.0, TileKind::Wall),
                Tile::new(2.0, 2.0, TileKind::Wall),
                Tile::new(1.0, 2.0, TileKind::Wall),
                Tile::new(0.0, 2.0, TileKind::Wall),
                Tile::new(-1.0, 2.0, TileKind::Wall),
                Tile::new(-2.0, 2.0, TileKind::Wall),
                Tile::new(-2.0, 1.0, TileKind::Wall),
                Tile::new(-3.0, 1.0, TileKind::Wall),
                Tile::new(-4.0, 1.0, TileKind::Wall),
                Tile::new(-5.0, 1.0, TileKind::Wall),
            ],
        }
    }

    pub fn init_physics_world(&self, world: &mut PhysicsWorld) {
        for tile in &self.tiles {
            tile.add_to_physics_world(world);
        }
    }

    pub fn reset(&mut self) {
        self.state = LevelState::Playing;
    }
}

impl Drawable for Level {
    fn draw(&self) {
        for tile in &self.tiles {
            tile.draw();
        }
    }
}

pub enum TileKind {
    Floor,
    Wall,
}

pub struct Tile {
    pos: Vec2f,
    kind: TileKind,
    z: f32,
}

impl Tile {
    pub fn new(x: f32, y: f32, kind: TileKind) -> Self {
        Self {
            pos: vec2f(x, y),
            kind,
            z: 0.0,
        }
    }

    pub fn coords(&self) -> Vec2f {
        self.pos
    }

    pub fn add_to_physics_world(&self, world: &mut PhysicsWorld) -> Option<ColliderHandle> {
        let collider = match self.kind {
            TileKind::Floor => {
                return None;
            }
            TileKind::Wall => ColliderBuilder::cuboid(0.5, 0.5).friction(0.0).build(),
        };
        let body = RigidBodyBuilder::fixed()
            .translation(self.coords().to_rapier())
            .build();
        let body_handle = world.bodies.insert(body);
        let collider_handle =
            world
                .colliders
                .insert_with_parent(collider, body_handle, &mut world.bodies);

        Some(collider_handle)
    }
}

impl Drawable for Tile {
    fn draw(&self) {
        let size = 1.0;
        draw_rectangle(
            self.pos.x - size / 2.0,
            self.pos.y - size / 2.0,
            size,
            size,
            match self.kind {
                TileKind::Floor => WHITE,
                TileKind::Wall => GRAY,
            },
        );
    }
}
