use macroquad::prelude::*;
use rapier2d::math::Vector as RapierVec2;
use rapier2d::prelude::*;

use crate::constants::PIXELS_PER_TILE;
use crate::models::vec2f::Vec2f;

// Sprite sizes in tiles.
const SHADOW_RADIUS_X: f32 = 11.0 / PIXELS_PER_TILE;
const SHADOW_RADIUS_Y: f32 = 5.0 / PIXELS_PER_TILE;
const SPRITE_HALF_WIDTH: f32 = 11.0 / PIXELS_PER_TILE;
const SPRITE_HEIGHT: f32 = 42.0 / PIXELS_PER_TILE;

pub struct Player {
    body_handle: Option<RigidBodyHandle>,
    collider_handle: Option<ColliderHandle>,
}

impl Player {
    pub fn new() -> Self {
        Self {
            body_handle: None,
            collider_handle: None,
        }
    }

    pub fn set_coords(&mut self, pos: Vec2f, world: &mut PhysicsWorld) {
        let Some(handle) = self.body_handle else {
            return;
        };

        if let Some(body) = world.bodies.get_mut(handle) {
            body.set_translation(pos.to_rapier(), true);
            body.set_linvel(RapierVec2::ZERO, true);
        }
    }

    pub fn coords(&self, world: &PhysicsWorld) -> Vec2f {
        let Some(handle) = self.body_handle else {
            return Vec2f::ZERO;
        };

        let Some(body) = world.bodies.get(handle) else {
            return Vec2f::ZERO;
        };

        let center = body.translation();
        Vec2f::new(center.x, center.y)
    }

    pub fn init_physics_world(&mut self, world: &mut PhysicsWorld) {
        let body = RigidBodyBuilder::dynamic()
            .translation(Vec2f::ZERO.to_rapier())
            .lock_rotations()
            .build();
        let body_handle = world.bodies.insert(body);

        let collider = ColliderBuilder::round_cuboid(0.20, 0.12, 0.05)
            .friction(0.0)
            .build();
        let collider_handle =
            world
                .colliders
                .insert_with_parent(collider, body_handle, &mut world.bodies);

        self.body_handle = Some(body_handle);
        self.collider_handle = Some(collider_handle);
    }

    pub fn update(&self, world: &mut PhysicsWorld) {
        let speed = 7.0;
        let Some(handle) = self.body_handle else {
            return;
        };

        let mut dir = RapierVec2::ZERO;
        if is_key_down(KeyCode::D) || is_key_down(KeyCode::Right) {
            dir.x += 1.0;
        }
        if is_key_down(KeyCode::A) || is_key_down(KeyCode::Left) {
            dir.x -= 1.0;
        }
        if is_key_down(KeyCode::S) || is_key_down(KeyCode::Down) {
            dir.y += 1.0;
        }
        if is_key_down(KeyCode::W) || is_key_down(KeyCode::Up) {
            dir.y -= 1.0;
        }

        let vel = if dir != RapierVec2::ZERO {
            dir.normalize() * speed
        } else {
            RapierVec2::ZERO
        };

        if let Some(body) = world.bodies.get_mut(handle) {
            body.set_linvel(RapierVec2::new(vel.x, vel.y), true);
        }
    }

    pub fn draw_at(&self, pos: Vec2f) {
        // Shadow and tall 3/4 sprite, anchored at the feet.
        draw_ellipse(
            pos.x,
            pos.y,
            SHADOW_RADIUS_X,
            SHADOW_RADIUS_Y,
            0.0,
            Color::new(0.0, 0.0, 0.0, 0.35),
        );
        draw_rectangle(
            pos.x - SPRITE_HALF_WIDTH,
            pos.y - SPRITE_HEIGHT,
            SPRITE_HALF_WIDTH * 2.0,
            SPRITE_HEIGHT,
            SKYBLUE,
        );
    }
}
