use std::collections::HashMap;

use macroquad::{
    file::load_string,
    math::Rect,
    texture::{FilterMode, load_texture},
};
use rapier2d::prelude::*;
use tiled::{GroupLayer, Layer, Loader, Map, Object, Tileset};

use crate::models::traits::Drawable;
use crate::models::vec2f::{Vec2f, vec2f};

#[derive(PartialEq, Eq, Clone, Copy, Debug)]
pub enum LevelState {
    Playing,
    Paused,
    Completed,
}

pub struct Level {
    map: Map,
    tileset: Tileset,
}

impl Level {
    const MAP_LAYER: &str = "map";
    const WALLS_LAYER: &str = "walls";
    const OBJECTS_LAYER: &str = "objects";
    const START_OBJECT: &str = "start";
    const END_OBJECT: &str = "end";

    pub async fn new(name: &str) -> Self {
        let mut loader = Loader::new();
        let map_path = format!("assets/levels/{name}/map.tmx");
        let tileset_path = format!("assets/levels/{name}/tileset.png");

        let map = loader.load_tmx_map(map_path).unwrap();
        let tileset = loader.load_tsx_tileset(tileset_path).unwrap();

        Self { map, tileset }
    }

    fn iter_map_group_layers(&self) -> impl Iterator<Item = Layer> {
        self.map
            .layers()
            .filter(|layer| layer.as_group_layer().is_some())
    }

    pub fn list_timelines(&self) -> Vec<String> {
        self.iter_map_group_layers()
            .map(|layer| layer.name.clone())
            .collect()
    }

    fn get_object(&self, object_name: &str) -> Option<Object<'_>> {
        self.iter_map_group_layers()
            .filter_map(|layer| layer.as_group_layer())
            .find_map(|group| {
                group
                    .layers()
                    .find(|layer| layer.name == Self::OBJECTS_LAYER)?
                    .as_object_layer()?
                    .objects()
                    .find(|object| object.name == object_name)
            })
    }

    fn get_object_coords(&self, object: Object) -> (f32, f32) {
        let tile_x = (object.x / self.map.tile_width as f32).floor();
        let tile_y = (object.y / self.map.tile_height as f32).floor();
        (tile_x, tile_y)
    }

    pub fn get_start_coords(&self) -> (String, (f32, f32)) {
        self.get_object(Self::START_OBJECT)
            .map(|object| (object.name.clone(), self.get_object_coords(object)))
            .expect("Expected start object")
    }

    pub fn get_end_coords(&self) -> (String, (f32, f32)) {
        self.get_object(Self::END_OBJECT)
            .map(|object| (object.name.clone(), self.get_object_coords(object)))
            .expect("Expected end object")
    }

    pub fn init_physics_world(&self, worlds: &mut HashMap<String, PhysicsWorld>) {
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
        // let width = self.map.raw_tiled_map.width as f32;
        // let height = self.map.raw_tiled_map.height as f32;

        // // Macroquad draws rects with top left as center, but we want the center to be the unit coord.
        // let dest = Rect::new(-width / 2.0 - 0.5, -height / 2.0 - 0.5, width, height);

        // if self.map.contains_layer(Self::MAP_LAYER) {
        //     self.map.draw_tiles(Self::MAP_LAYER, dest, None);
        // }
    }
}
