use macroquad::prelude::*;

const PAUSE_LABEL: &str = "Paused";
const BACK_LABEL: &str = "Back to Main Menu";
const BACK_WIDTH: f32 = 300.0;
const BACK_HEIGHT: f32 = 60.0;

fn back_rect() -> Rect {
    Rect::new(
        (screen_width() - BACK_WIDTH) / 2.0,
        screen_height() / 2.0 + 20.0,
        BACK_WIDTH,
        BACK_HEIGHT,
    )
}

fn back_hovered() -> bool {
    let (mx, my) = mouse_position();
    back_rect().contains(vec2(mx, my))
}

pub fn back_clicked() -> bool {
    back_hovered() && is_mouse_button_pressed(MouseButton::Left)
}

pub fn draw_pause_menu() {
    let overlay = Color::new(0.0, 0.0, 0.0, 0.6);
    draw_rectangle(0.0, 0.0, screen_width(), screen_height(), overlay);

    let title_size = 48;
    let title = measure_text(PAUSE_LABEL, None, title_size, 1.0);
    draw_text(
        PAUSE_LABEL,
        (screen_width() - title.width) / 2.0,
        screen_height() / 2.0 - 40.0,
        title_size as f32,
        WHITE,
    );

    let rect = back_rect();
    let fill = if back_hovered() { LIGHTGRAY } else { GRAY };
    draw_rectangle(rect.x, rect.y, rect.w, rect.h, fill);

    let size = 28;
    let text = measure_text(BACK_LABEL, None, size, 1.0);
    draw_text(
        BACK_LABEL,
        rect.x + (rect.w - text.width) / 2.0,
        rect.y + (rect.h + text.height - text.offset_y) / 2.0,
        size as f32,
        BLACK,
    );
}
