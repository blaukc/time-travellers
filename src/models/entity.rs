use macroquad::window::{screen_height, screen_width};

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
            base: Entity {
                x: screen_width() / 2.0,
                y: screen_height() / 2.0,
            },
        }
    }
}
