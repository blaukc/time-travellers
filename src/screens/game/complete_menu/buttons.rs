use macroquad::prelude::*;

const TITLE_LABEL: &str = "Level Completed";
const MAIN_MENU_LABEL: &str = "Main Menu";
const NEXT_LEVEL_LABEL: &str = "Next Level";

const BUTTON_WIDTH: f32 = 200.0;
const BUTTON_HEIGHT: f32 = 56.0;
const MARGIN: f32 = 24.0;
const GAP: f32 = 12.0;

fn next_level_rect() -> Rect {
    Rect::new(
        screen_width() - MARGIN - BUTTON_WIDTH,
        screen_height() - MARGIN - BUTTON_HEIGHT,
        BUTTON_WIDTH,
        BUTTON_HEIGHT,
    )
}

fn main_menu_rect() -> Rect {
    let next = next_level_rect();
    Rect::new(
        next.x - GAP - BUTTON_WIDTH,
        next.y,
        BUTTON_WIDTH,
        BUTTON_HEIGHT,
    )
}

fn hovered(rect: Rect) -> bool {
    let (mx, my) = mouse_position();
    rect.contains(vec2(mx, my))
}

pub fn main_menu_clicked() -> bool {
    hovered(main_menu_rect()) && is_mouse_button_pressed(MouseButton::Left)
}

pub fn next_level_clicked() -> bool {
    hovered(next_level_rect()) && is_mouse_button_pressed(MouseButton::Left)
}

fn draw_title() {
    let size = 48;
    let text = measure_text(TITLE_LABEL, None, size, 1.0);
    draw_text(
        TITLE_LABEL,
        (screen_width() - text.width) / 2.0,
        screen_height() / 2.0 - 40.0,
        size as f32,
        WHITE,
    );
}

fn draw_button(rect: Rect, label: &str, is_hovered: bool) {
    let fill = if is_hovered { LIGHTGRAY } else { GRAY };
    draw_rectangle(rect.x, rect.y, rect.w, rect.h, fill);

    let size = 28;
    let text = measure_text(label, None, size, 1.0);
    draw_text(
        label,
        rect.x + (rect.w - text.width) / 2.0,
        rect.y + (rect.h + text.height - text.offset_y) / 2.0,
        size as f32,
        BLACK,
    );
}

pub fn draw_completed_menu() {
    let overlay = Color::new(0.0, 0.0, 0.0, 0.6);
    draw_rectangle(0.0, 0.0, screen_width(), screen_height(), overlay);

    draw_title();

    let main_menu = main_menu_rect();
    draw_button(main_menu, MAIN_MENU_LABEL, hovered(main_menu));

    let next_level = next_level_rect();
    draw_button(next_level, NEXT_LEVEL_LABEL, hovered(next_level));
}
