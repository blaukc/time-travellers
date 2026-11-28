use macroquad::{
    color::YELLOW,
    input::{KeyCode, is_key_pressed},
    math::{Vec2, vec2},
    shapes::draw_circle,
};

use crate::models::traits::{Drawable, Updatable};

pub struct Entity {
    pub x: f32,
    pub y: f32,
}

pub struct Player {
    pub base: Entity,
}

impl Player {
    pub fn new() -> Self {
        Self {
            base: Entity { x: 0.0, y: 0.0 },
        }
    }

    pub fn position(&self) -> Vec2 {
        vec2(self.base.x, self.base.y)
    }
}

impl Drawable for Player {
    fn draw(&self) {
        draw_circle(self.base.x, self.base.y, 0.3, YELLOW);
    }
}

impl Updatable for Player {
    fn update(&mut self, _: f32) {
        if is_key_pressed(KeyCode::Right) || is_key_pressed(KeyCode::D) {
            self.base.x += 1.0;
        }
        if is_key_pressed(KeyCode::Left) || is_key_pressed(KeyCode::A) {
            self.base.x -= 1.0;
        }
        if is_key_pressed(KeyCode::Down) || is_key_pressed(KeyCode::S) {
            self.base.y += 1.0;
        }
        if is_key_pressed(KeyCode::Up) || is_key_pressed(KeyCode::W) {
            self.base.y -= 1.0;
        }
    }
}
