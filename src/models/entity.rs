use macroquad::experimental::animation::{AnimatedSprite, Animation};
use macroquad::prelude::*;
use rapier2d::math::Vector as RapierVec2;
use rapier2d::prelude::*;

use crate::constants::PIXELS_PER_TILE;
use crate::models::vec2f::Vec2f;

// Sprite sizes in tiles.
const SHADOW_RADIUS_X: f32 = 11.0 / PIXELS_PER_TILE;
const SHADOW_RADIUS_Y: f32 = 5.0 / PIXELS_PER_TILE;
const SHADOW_OFFSET_Y: f32 = -3.0 / PIXELS_PER_TILE;

pub struct Player {
    body_handle: Option<RigidBodyHandle>,
    collider_handle: Option<ColliderHandle>,
    texture: Texture2D,
    sprite: AnimatedSprite,
}

impl Player {
    pub async fn new() -> Self {
        let texture = load_texture("assets/sprites/duck/duck.png").await.unwrap();
        texture.set_filter(FilterMode::Nearest);
        let mut sprite = AnimatedSprite::new(
            32,
            64,
            &[
                Animation {
                    name: "duck".to_string(),
                    row: 0,
                    frames: 1,
                    fps: 6,
                },
                Animation {
                    name: "duck".to_string(),
                    row: 1,
                    frames: 5,
                    fps: 6,
                },
            ],
            true,
        );
        sprite.set_animation(1);

        Self {
            body_handle: None,
            collider_handle: None,
            sprite,
            texture,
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

    fn update_sprite(&mut self) {
        self.sprite.update();
    }

    fn update_movement(&self, world: &mut PhysicsWorld) {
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

    pub fn update(&mut self, world: &mut PhysicsWorld) {
        self.update_sprite();
        self.update_movement(world);
    }

    pub fn draw_at(&self, pos: Vec2f) {
        draw_ellipse(
            pos.x,
            pos.y + SHADOW_OFFSET_Y,
            SHADOW_RADIUS_X,
            SHADOW_RADIUS_Y,
            0.0,
            Color::new(0.0, 0.0, 0.0, 0.35),
        );
        let player_frame = self.sprite.frame();
        draw_texture_ex(
            &self.texture,
            pos.x - player_frame.source_rect.w / PIXELS_PER_TILE / 2.0,
            pos.y - player_frame.source_rect.h / PIXELS_PER_TILE,
            WHITE,
            DrawTextureParams {
                dest_size: Some(player_frame.dest_size / PIXELS_PER_TILE),
                source: Some(player_frame.source_rect),
                ..Default::default()
            },
        );
    }
}
