use macroquad::{color::WHITE, shapes::draw_rectangle};

use crate::models::traits::Drawable;

pub struct Level {
    pub starting_coords: (i32, i32),
    pub tiles: Vec<Tile>,
}

impl Level {
    pub fn new() -> Self {
        Self {
            starting_coords: (0, 0),
            tiles: vec![
                Tile::new(-1.0, -1.0),
                Tile::new(-1.0, 0.0),
                Tile::new(-1.0, 1.0),
                Tile::new(0.0, -1.0),
                Tile::new(0.0, 0.0),
                Tile::new(0.0, 1.0),
                Tile::new(1.0, -1.0),
                Tile::new(1.0, 0.0),
                Tile::new(1.0, 1.0),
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

pub struct Tile {
    pub x: f32,
    pub y: f32,
}

impl Tile {
    pub fn new(x: f32, y: f32) -> Self {
        Self { x, y }
    }
}

impl Drawable for Tile {
    fn draw(&self) {
        let size = 1.0;
        draw_rectangle(self.x - size / 2.0, self.y - size / 2.0, size, size, WHITE);
    }
}
