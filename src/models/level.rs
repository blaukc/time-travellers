use std::collections::HashMap;

use macroquad::{
    file::load_string,
    math::Rect,
    texture::{FilterMode, load_texture},
};
use rapier2d::prelude::*;
use tiled::{Layer, Loader, Map, Object, TileLayer, Tileset};

use crate::models::traits::Drawable;
use crate::models::vec2f::{Vec2f, vec2f};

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

    fn map_center_offset(&self) -> Vec2f {
        vec2f(self.map.width as f32 / 2.0, self.map.height as f32 / 2.0)
    }

    fn get_map_layer(&self, group_name: &str) -> Option<TileLayer<'_>> {
        self.iter_map_group_layers()
            .filter(|layer| layer.name == group_name)
            .filter_map(|layer| layer.as_group_layer())
            .find_map(|group| {
                group
                    .layers()
                    .find(|layer| layer.name == Self::WALLS_LAYER)?
                    .as_tile_layer()
            })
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

    fn get_object_coords(&self, object: Object) -> Vec2f {
        let tile_x = (object.x / self.map.tile_width as f32).floor();
        let tile_y = (object.y / self.map.tile_height as f32).floor();
        vec2f(tile_x, tile_y) - self.map_center_offset()
    }

    pub fn get_start_coords(&self) -> (String, Vec2f) {
        self.get_object(Self::START_OBJECT)
            .map(|object| (object.name.clone(), self.get_object_coords(object)))
            .expect("Expected start object")
    }

    pub fn get_end_coords(&self) -> (String, Vec2f) {
        self.get_object(Self::END_OBJECT)
            .map(|object| (object.name.clone(), self.get_object_coords(object)))
            .expect("Expected end object")
    }

    fn add_wall_physics(&self, world: &mut PhysicsWorld, pos: Vec2f) {
        let body = RigidBodyBuilder::fixed()
            .translation(pos.to_rapier())
            .build();
        let body_handle = world.bodies.insert(body);

        let collider = ColliderBuilder::cuboid(0.5, 0.5).friction(0.0).build();
        world
            .colliders
            .insert_with_parent(collider, body_handle, &mut world.bodies);
    }

    fn init_map_physics(&self, world: &mut PhysicsWorld, world_name: &str) {
        world.gravity = Vector::ZERO;
        let Some(TileLayer::Finite(map_layer)) = self.get_map_layer(&world_name) else {
            return;
        };
        let center = self.map_center_offset();

        for y in 0..self.map.height {
            for x in 0..self.map.width {
                if map_layer.get_tile(x as i32, y as i32).is_some() {
                    self.add_wall_physics(world, vec2f(x as f32, y as f32) - center);
                }
            }
        }
    }

    pub fn init_level_physics(&self, worlds: &mut HashMap<String, PhysicsWorld>) {
        self.iter_map_group_layers().for_each(|layer| {
            let world_name = layer.name.clone();
            let mut world = PhysicsWorld::new();
            self.init_map_physics(&mut world, &world_name);

            worlds.insert(world_name, world);
        });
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
