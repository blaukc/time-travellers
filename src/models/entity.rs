use macroquad::{
    color::YELLOW,
    input::{KeyCode, is_key_down},
    math::{Vec2, vec2},
    shapes::draw_circle,
};

use crate::models::{level::Tile, traits::Drawable};

pub struct Entity {
    pub x: f32,
    pub y: f32,
}

pub struct Player {
    pub base: Entity,
    pub target_coord: Option<(f32, f32)>,
}

impl Player {
    pub fn new() -> Self {
        Self {
            base: Entity { x: 0.0, y: 0.0 },
            target_coord: None,
        }
    }

    pub fn set_coords(&mut self, x: f32, y: f32) {
        self.base.x = x;
        self.base.y = y;
    }

    pub fn position(&self) -> Vec2 {
        vec2(self.base.x, self.base.y)
    }

    pub fn update(&mut self, tiles: &Vec<Tile>, dt: f32) {
        let speed = 5.0;

        if self.target_coord.is_none() {
            let mut target_x = self.base.x;
            let mut target_y = self.base.y;

            if is_key_down(KeyCode::Right) || is_key_down(KeyCode::D) {
                target_x += 1.0;
            } else if is_key_down(KeyCode::Left) || is_key_down(KeyCode::A) {
                target_x -= 1.0;
            } else if is_key_down(KeyCode::Down) || is_key_down(KeyCode::S) {
                target_y += 1.0;
            } else if is_key_down(KeyCode::Up) || is_key_down(KeyCode::W) {
                target_y -= 1.0;
            }

            let curr_tile = tiles
                .iter()
                .find(|tile| tile.position() == (self.base.x, self.base.y));
            let target_tile = tiles
                .iter()
                .find(|tile| tile.position() == (target_x, target_y));

            if let Some(curr) = curr_tile
                && let Some(target) = target_tile
            {
                if curr.is_walkable(target) {
                    self.target_coord = Some((target_x, target_y));
                }
            }
        }

        if let Some((tx, ty)) = self.target_coord {
            let diff_x = tx - self.base.x;
            let diff_y = ty - self.base.y;

            if diff_x.abs() > 0.001 {
                self.base.x += diff_x.signum() * (speed * dt).min(diff_x.abs());
            } else if diff_y.abs() > 0.001 {
                self.base.y += diff_y.signum() * (speed * dt).min(diff_y.abs());
            }

            if (tx - self.base.x).abs() <= 0.001 && (ty - self.base.y).abs() <= 0.001 {
                self.base.x = tx;
                self.base.y = ty;
                self.target_coord = None;
            }
        }
    }
}

impl Drawable for Player {
    fn draw(&self) {
        draw_circle(self.base.x, self.base.y, 0.3, YELLOW);
    }
}
