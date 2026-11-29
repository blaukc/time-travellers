use macroquad::{color::WHITE, shapes::draw_rectangle};

use crate::models::traits::Drawable;

pub struct Level {
    pub starting_coords: (f32, f32),
    pub tiles: Vec<Tile>,
}

impl Level {
    pub fn new() -> Self {
        Self {
            starting_coords: (-4.0, 0.0),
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
    pub x: f32,
    pub y: f32,
    enter_from: u32,
    exit_from: u32,
}

impl Tile {
    pub fn new(x: f32, y: f32) -> Self {
        Self {
            x,
            y,
            enter_from: OPEN,
            exit_from: OPEN,
        }
    }

    pub fn position(&self) -> (f32, f32) {
        (self.x, self.y)
    }

    fn can_exit(&self, other: &Tile) -> bool {
        if self.exit_from & FROM_UP > 0 && (self.x, self.y - 1.0) == other.position() {
            return true;
        }
        if self.exit_from & FROM_DOWN > 0 && (self.x, self.y + 1.0) == other.position() {
            return true;
        }
        if self.exit_from & FROM_LEFT > 0 && (self.x - 1.0, self.y) == other.position() {
            return true;
        }
        if self.exit_from & FROM_RIGHT > 0 && (self.x + 1.0, self.y) == other.position() {
            return true;
        }
        false
    }

    fn can_enter(&self, other: &Tile) -> bool {
        if other.enter_from & FROM_UP > 0 && (other.x, other.y - 1.0) == self.position() {
            return true;
        }
        if other.enter_from & FROM_DOWN > 0 && (other.x, other.y + 1.0) == self.position() {
            return true;
        }
        if other.enter_from & FROM_LEFT > 0 && (other.x - 1.0, other.y) == self.position() {
            return true;
        }
        if other.enter_from & FROM_RIGHT > 0 && (other.x + 1.0, other.y) == self.position() {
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
        draw_rectangle(self.x - size / 2.0, self.y - size / 2.0, size, size, WHITE);
    }
}
