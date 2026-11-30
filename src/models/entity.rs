use macroquad::{
    color::YELLOW,
    input::{KeyCode, is_key_down},
    math::Vec2,
    shapes::draw_circle,
};

use crate::models::{level::Tile, traits::Drawable};

pub struct Entity {
    pub pos: Vec2,
}

pub struct Player {
    pub base: Entity,
    pub target_coord: Option<Vec2>,
}

impl Player {
    pub fn new() -> Self {
        Self {
            base: Entity { pos: Vec2::ZERO },
            target_coord: None,
        }
    }

    pub fn set_coords(&mut self, pos: Vec2) {
        self.base.pos = pos;
    }

    pub fn coords(&self) -> Vec2 {
        self.base.pos
    }

    pub fn update(&mut self, tiles: &Vec<Tile>, dt: f32) {
        let speed = 5.0;

        if self.target_coord.is_none() {
            let mut target = self.base.pos;

            if is_key_down(KeyCode::Right) || is_key_down(KeyCode::D) {
                target.x += 1.0;
            } else if is_key_down(KeyCode::Left) || is_key_down(KeyCode::A) {
                target.x -= 1.0;
            } else if is_key_down(KeyCode::Down) || is_key_down(KeyCode::S) {
                target.y += 1.0;
            } else if is_key_down(KeyCode::Up) || is_key_down(KeyCode::W) {
                target.y -= 1.0;
            }

            let curr_tile = tiles.iter().find(|tile| tile.coords() == self.base.pos);
            let target_tile = tiles.iter().find(|tile| tile.coords() == target);

            if let Some(curr) = curr_tile
                && let Some(target_tile) = target_tile
            {
                if curr.is_walkable(target_tile) {
                    self.target_coord = Some(target);
                }
            }
        }

        if let Some(target) = self.target_coord {
            let diff = target - self.base.pos;

            if diff.x.abs() > 0.001 {
                self.base.pos.x += diff.x.signum() * (speed * dt).min(diff.x.abs());
            } else if diff.y.abs() > 0.001 {
                self.base.pos.y += diff.y.signum() * (speed * dt).min(diff.y.abs());
            }

            if (target.x - self.base.pos.x).abs() <= 0.001
                && (target.y - self.base.pos.y).abs() <= 0.001
            {
                self.base.pos = target;
                self.target_coord = None;
            }
        }
    }
}

impl Drawable for Player {
    fn draw(&self) {
        draw_circle(self.base.pos.x, self.base.pos.y, 0.3, YELLOW);
    }
}
