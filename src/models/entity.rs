use macroquad::experimental::animation::{AnimatedSprite, Animation, AnimationFrame};
use macroquad::math::Vec2 as MqVec2;
use macroquad::prelude::*;
use rapier2d::math::Vec2 as RapierVec2;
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
    sprite: Sprite,
}

impl Player {
    pub async fn new() -> Self {
        Self {
            body_handle: None,
            collider_handle: None,
            sprite: Sprite::new("duck").await,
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

    pub fn init_world_physics_at(&mut self, world: &mut PhysicsWorld, pos: Vec2f) {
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

        self.set_coords(pos, world);
    }

    fn remove_world_physics(&mut self, world: &mut PhysicsWorld) {
        if let Some(handle) = self.body_handle.take() {
            let _ = world.remove_body(handle);
        } else if let Some(handle) = self.collider_handle.take() {
            let _ = world.remove_collider(handle);
        }

        self.collider_handle = None;
    }

    pub fn transfer_world_physics(
        &mut self,
        current_world: &mut PhysicsWorld,
        next_world: &mut PhysicsWorld,
    ) {
        let pos = self.coords(current_world);

        self.remove_world_physics(current_world);
        self.init_world_physics_at(next_world, pos);
    }

    fn update_movement(&mut self, world: &mut PhysicsWorld) {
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

        if dir.x > 0.0 {
            self.sprite.set_direction(SpriteDirection::Right);
        } else if dir.x < 0.0 {
            self.sprite.set_direction(SpriteDirection::Left);
        }

        let moving = dir != RapierVec2::ZERO;
        self.sprite.set_animation(if moving {
            SpriteAnimation::Walking
        } else {
            SpriteAnimation::Idle
        });

        let vel = if moving {
            dir.normalize() * speed
        } else {
            RapierVec2::ZERO
        };

        if let Some(body) = world.bodies.get_mut(handle) {
            body.set_linvel(RapierVec2::new(vel.x, vel.y), true);
        }
    }

    pub fn update(&mut self, world: &mut PhysicsWorld) {
        self.update_movement(world);
        self.sprite.update_animation();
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
        draw_texture_ex(
            &self.sprite.texture,
            pos.x - self.sprite.frame_width() / 2.0,
            pos.y - self.sprite.frame_height(),
            WHITE,
            DrawTextureParams {
                dest_size: Some(self.sprite.frame_dest_size()),
                source: Some(self.sprite.frame().source_rect),
                flip_x: self.sprite.direction == SpriteDirection::Left,
                ..Default::default()
            },
        );
    }
}

#[derive(PartialEq)]
enum SpriteDirection {
    Left,
    Right,
}

enum SpriteAnimation {
    Idle = 0,
    Walking = 1,
}

struct Sprite {
    pub texture: Texture2D,
    pub animation: AnimatedSprite,
    pub direction: SpriteDirection,
}

impl Sprite {
    pub async fn new(name: &str) -> Self {
        let name_path = format!("assets/sprites/{name}/{name}.png");
        let texture = load_texture(&name_path).await.unwrap();
        texture.set_filter(FilterMode::Nearest);
        let animation = AnimatedSprite::new(
            32,
            64,
            &[
                Animation {
                    name: format!("{name} idle"),
                    row: 0,
                    frames: 5,
                    fps: 5,
                },
                Animation {
                    name: format!("{name} walking"),
                    row: 1,
                    frames: 5,
                    fps: 10,
                },
            ],
            true,
        );

        Self {
            texture,
            animation,
            direction: SpriteDirection::Right,
        }
    }

    pub fn update_animation(&mut self) {
        self.animation.update();
    }

    pub fn set_animation(&mut self, idx: SpriteAnimation) {
        self.animation.set_animation(idx as usize);
    }

    pub fn set_direction(&mut self, direction: SpriteDirection) {
        self.direction = direction;
    }

    fn frame(&self) -> AnimationFrame {
        self.animation.frame()
    }

    pub fn frame_width(&self) -> f32 {
        self.frame().source_rect.w / PIXELS_PER_TILE
    }

    pub fn frame_height(&self) -> f32 {
        self.frame().source_rect.h / PIXELS_PER_TILE
    }

    pub fn frame_dest_size(&self) -> MqVec2 {
        self.frame().dest_size / PIXELS_PER_TILE
    }
}
