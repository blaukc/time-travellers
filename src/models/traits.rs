pub trait Drawable {
    fn draw(&self);
}

pub trait Updatable {
    fn update(&mut self, dt: f32);
}
