use macroquad::prelude::*;

const TEXT_SIZE: u16 = 28;

#[derive(Clone, Copy)]
pub struct Button {
    label: &'static str,
    rect: Rect,
}

impl Button {
    pub fn new(label: &'static str, rect: Rect) -> Self {
        Self { label, rect }
    }

    pub fn text(&self) -> &'static str {
        self.label
    }

    pub fn rect(&self) -> Rect {
        self.rect
    }

    pub fn hovered(&self) -> bool {
        let (mx, my) = mouse_position();
        self.rect.contains(vec2(mx, my))
    }

    pub fn clicked(&self) -> bool {
        self.hovered() && is_mouse_button_pressed(MouseButton::Left)
    }

    pub fn draw(&self) {
        let rect = self.rect();
        let label = self.text();
        let fill = if self.hovered() { LIGHTGRAY } else { GRAY };
        draw_rectangle(rect.x, rect.y, rect.w, rect.h, fill);

        let text = measure_text(label, None, TEXT_SIZE, 1.0);
        draw_text(
            label,
            rect.x + (rect.w - text.width) / 2.0,
            rect.y + (rect.h + text.height - text.offset_y) / 2.0,
            TEXT_SIZE as f32,
            BLACK,
        );
    }
}
