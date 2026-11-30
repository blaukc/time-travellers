use macroquad::{
    color::WHITE,
    math::{Vec2, vec2},
    shapes::draw_rectangle,
};

use crate::models::traits::Drawable;

#[derive(PartialEq, Eq, Clone, Copy, Debug)]
pub enum LevelState {
    Playing,
    Paused,
    Completed,
}

pub struct Level {
    pub state: LevelState,
    pub start_coords: Vec2,
    pub end_coords: Vec2,
    pub tiles: Vec<Tile>,
}

impl Level {
    pub fn new() -> Self {
        Self {
            state: LevelState::Playing,
            start_coords: vec2(-4.0, 0.0),
            end_coords: vec2(4.0, 0.0),
            tiles: vec![
                Tile::new(-4.0, 0.0),
                Tile::new(-3.0, 0.0),
                Tile::new(-2.0, 0.0),
                Tile::new(-1.0, -1.0),
                Tile::new(-1.0, 0.0),
                Tile::new(-1.0, 1.0),
                Tile::new(0.0, -1.0),
                Tile::new(0.0, 0.0),
                Tile::new(0.0, 1.0),
                Tile::new(1.0, -1.0),
                Tile::new(1.0, 0.0),
                Tile::new(1.0, 1.0),
                Tile::new(2.0, 0.0),
                Tile::new(3.0, 0.0),
                Tile::new(4.0, 0.0),
            ],
        }
    }
}

impl Drawable for Level {
    fn draw(&self) {
        for tile in &self.tiles {
            tile.draw();
        }
    }
}

pub const FROM_UP: u32 = 0b0001;
pub const FROM_DOWN: u32 = 0b0010;
pub const FROM_LEFT: u32 = 0b0100;
pub const FROM_RIGHT: u32 = 0b1000;
pub const OPEN: u32 = 0b1111;

pub struct Tile {
    pub pos: Vec2,
    enter_from: u32,
    exit_from: u32,
}

impl Tile {
    pub fn new(x: f32, y: f32) -> Self {
        Self {
            pos: vec2(x, y),
            enter_from: OPEN,
            exit_from: OPEN,
        }
    }

    pub fn coords(&self) -> Vec2 {
        self.pos
    }

    fn can_exit(&self, other: &Tile) -> bool {
        if self.exit_from & FROM_UP > 0 && self.pos + vec2(0.0, -1.0) == other.pos {
            return true;
        }
        if self.exit_from & FROM_DOWN > 0 && self.pos + vec2(0.0, 1.0) == other.pos {
            return true;
        }
        if self.exit_from & FROM_LEFT > 0 && self.pos + vec2(-1.0, 0.0) == other.pos {
            return true;
        }
        if self.exit_from & FROM_RIGHT > 0 && self.pos + vec2(1.0, 0.0) == other.pos {
            return true;
        }
        false
    }

    fn can_enter(&self, other: &Tile) -> bool {
        if other.enter_from & FROM_UP > 0 && other.pos + vec2(0.0, -1.0) == self.pos {
            return true;
        }
        if other.enter_from & FROM_DOWN > 0 && other.pos + vec2(0.0, 1.0) == self.pos {
            return true;
        }
        if other.enter_from & FROM_LEFT > 0 && other.pos + vec2(-1.0, 0.0) == self.pos {
            return true;
        }
        if other.enter_from & FROM_RIGHT > 0 && other.pos + vec2(1.0, 0.0) == self.pos {
            return true;
        }
        false
    }

    pub fn is_walkable(&self, other: &Tile) -> bool {
        self.can_exit(other) && self.can_enter(other)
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
            WHITE,
        );
    }
}
