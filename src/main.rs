use macroquad::prelude::*;
mod drawing;

const MOVE_VAL: f32 = 15.0;
const RADIUS: f32 = 12.0;

#[macroquad::main("mouseditor")]
async fn main() {
    let mut x_pos = screen_width() / 1.5;
    let mut y_pos = screen_height() / 1.5;

    let mut editor = drawing::editor::Editor::new();

    loop {
        clear_background(WHITE);

        if is_key_down(KeyCode::Right) || is_key_down(KeyCode::L) {
            x_pos = f32::min(screen_width() - RADIUS, x_pos + MOVE_VAL);
        } else if is_key_down(KeyCode::Left) || is_key_down(KeyCode::H) {
            x_pos = f32::max(RADIUS, x_pos - MOVE_VAL);
        } else if is_key_down(KeyCode::Up) || is_key_down(KeyCode::K) {
            y_pos = f32::max(RADIUS, y_pos - MOVE_VAL);
        } else if is_key_down(KeyCode::Down) || is_key_down(KeyCode::J) {
            y_pos = f32::min(screen_height() - RADIUS, y_pos + MOVE_VAL);
        } else if is_key_down(KeyCode::Escape) || is_key_down(KeyCode::Q) {
            break;
        } else if is_key_down(KeyCode::Enter) || is_key_down(KeyCode::Space) {
            // Take in keypress
            let ch: char;
            if editor.cur_pos % 2 != 0 {
                ch = 'o';
            } else {
                ch = 'e';
            }
            editor.insert_text(editor.cur_pos, ch);
        }

        draw_line(screen_width() / 2.0, 0.0, screen_width() / 2.0, screen_height(), 13.0, BLUE);
        drawing::keyboard::draw();
        drawing::label::draw();
        editor.draw();
        egui_macroquad::draw();
        draw_circle(x_pos, y_pos, RADIUS, RED);

        next_frame().await;
    }
}
