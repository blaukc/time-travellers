use macroquad::{
    file::load_string,
    math::Rect,
    texture::{FilterMode, load_texture},
};
use macroquad_tiled as tiled;
use rapier2d::prelude::*;

use crate::models::traits::Drawable;
use crate::models::vec2f::{Vec2f, vec2f};

#[derive(PartialEq, Eq, Clone, Copy, Debug)]
pub enum LevelState {
    Playing,
    Paused,
    Completed,
}

pub struct Level {
    pub state: LevelState,
    pub start_coords: Vec2f,
    pub end_coords: Vec2f,
    map: tiled::Map,
}

impl Level {
    const MAP_LAYER: &str = "map";
    const WALLS_LAYER: &str = "walls";
    const POINTS_LAYER: &str = "points";
    const START_OBJECT: &str = "start";
    const END_OBJECT: &str = "end";

    pub async fn new(name: &str) -> Self {
        let tileset_path = format!("assets/levels/{name}/tileset.png");
        let map_path = format!("assets/levels/{name}/map.tmj");

        let tileset = load_texture(&tileset_path).await.unwrap();
        tileset.set_filter(FilterMode::Nearest);

        let map_json = load_string(&map_path).await.unwrap();
        // macroquad-tiled 0.2 reads object layers as "objectlayer",
        // but Tiled exports them as "objectgroup".
        let map_json = map_json.replace("\"objectgroup\"", "\"objectlayer\"");
        let map = tiled::load_map(&map_json, &[("tileset.png", tileset)], &[]).unwrap();

        let width = map.raw_tiled_map.width as f32;
        let height = map.raw_tiled_map.height as f32;

        let mut start = None;
        let mut end = None;

        if let Some(points) = map.layers.get(Self::POINTS_LAYER) {
            for object in &points.objects {
                let pos = vec2f(
                    object.tile_x as f32 - width / 2.0,
                    object.tile_y as f32 - height / 2.0,
                );

                match object.name.as_str() {
                    Self::START_OBJECT => start = Some(pos),
                    Self::END_OBJECT => end = Some(pos),
                    _ => {}
                }
            }
        }

        Self {
            state: LevelState::Playing,
            start_coords: start.expect("map needs a start object"),
            end_coords: end.expect("map needs an end object"),
            map,
        }
    }

    pub fn init_physics_world(&self, world: &mut PhysicsWorld) {
        let Some(layer) = self.map.layers.get(Self::WALLS_LAYER) else {
            return;
        };

        let half_w = layer.width as f32 / 2.0;
        let half_h = layer.height as f32 / 2.0;

        for (index, tile) in layer.data.iter().enumerate() {
            if tile.is_none() {
                continue;
            }

            let col = (index % layer.width as usize) as f32;
            let row = (index / layer.width as usize) as f32;
            Self::add_wall_tile(world, vec2f(col - half_w, row - half_h));
        }
    }

    fn add_wall_tile(world: &mut PhysicsWorld, pos: Vec2f) {
        let body = RigidBodyBuilder::fixed()
            .translation(pos.to_rapier())
            .build();
        let body_handle = world.bodies.insert(body);

        let collider = ColliderBuilder::cuboid(0.5, 0.5).friction(0.0).build();
        world
            .colliders
            .insert_with_parent(collider, body_handle, &mut world.bodies);
    }

    pub fn reset(&mut self) {
        self.state = LevelState::Playing;
    }
}

impl Drawable for Level {
    fn draw(&self) {
        let width = self.map.raw_tiled_map.width as f32;
        let height = self.map.raw_tiled_map.height as f32;

        // Macroquad draws rects with top left as center, but we want the center to be the unit coord.
        let dest = Rect::new(-width / 2.0 - 0.5, -height / 2.0 - 0.5, width, height);

        if self.map.contains_layer(Self::MAP_LAYER) {
            self.map.draw_tiles(Self::MAP_LAYER, dest, None);
        }
    }
}
