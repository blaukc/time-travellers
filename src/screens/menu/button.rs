use macroquad::prelude::*;

const LABEL: &str = "Play";
const WIDTH: f32 = 220.0;
const HEIGHT: f32 = 50.0;

fn rect() -> Rect {
    Rect::new(
        (screen_width() - WIDTH) / 2.0,
        screen_height() / 2.0,
        WIDTH,
        HEIGHT,
    )
}

fn hovered() -> bool {
    let (mx, my) = mouse_position();
    rect().contains(vec2(mx, my))
}

pub fn clicked() -> bool {
    hovered() && is_mouse_button_pressed(MouseButton::Left)
}

pub fn draw() {
    let rect = rect();
    let fill = if hovered() { LIGHTGRAY } else { GRAY };
    draw_rectangle(rect.x, rect.y, rect.w, rect.h, fill);

    let size = 32;
    let text = measure_text(LABEL, None, size, 1.0);
    draw_text(
        LABEL,
        rect.x + (rect.w - text.width) / 2.0,
        rect.y + (rect.h + text.height - text.offset_y) / 2.0,
        size as f32,
        BLACK,
    );
}
