use macroquad::prelude::*;

const THICKNESS: f32 = 2.5;
const Y_STEP: f32 = 100.0;

pub fn draw() {
    for i in 0..3 {
        draw_line(
            screen_width() / 2.0,
            (screen_height() / 2.0) - (Y_STEP / 2.0) - (Y_STEP * (i as f32)),
            screen_width(),
            (screen_height() / 2.0) - (Y_STEP / 2.0) - (Y_STEP * (i as f32)),
            THICKNESS,
            DARKGRAY,
        );

        draw_line(
            screen_width() / 2.0,
            (screen_height() / 2.0) + (Y_STEP / 2.0) + (Y_STEP * (i as f32)),
            screen_width(),
            (screen_height() / 2.0) + (Y_STEP / 2.0) + (Y_STEP * (i as f32)),
            THICKNESS,
            DARKGRAY,
        );
    }

    for i in 1..=15 {
        draw_line(
            (screen_width() / 2.0) + (screen_width() * (i as f32) / 30.0),
            screen_height() / 2.0 - (Y_STEP * 2.0) - (Y_STEP / 2.0),
            (screen_width() / 2.0) + (screen_width() * (i as f32) / 30.0),
            screen_height() / 2.0 - Y_STEP - (Y_STEP / 2.0),
            THICKNESS,
            DARKGRAY,
        );

        draw_line(
            (screen_width() / 2.0) + (screen_width() * (i as f32) / 30.0),
            screen_height() / 2.0 - Y_STEP - (Y_STEP / 2.0),
            (screen_width() / 2.0) + (screen_width() * (i as f32) / 30.0),
            screen_height() / 2.0 - (Y_STEP / 2.0),
            THICKNESS,
            DARKGRAY,
        );

        draw_line(
            (screen_width() / 2.0) + (screen_width() * (i as f32) / 30.0),
            screen_height() / 2.0 - (Y_STEP / 2.0),
            (screen_width() / 2.0) + (screen_width() * (i as f32) / 30.0),
            screen_height() / 2.0 + (Y_STEP / 2.0),
            THICKNESS,
            DARKGRAY,
        );

        draw_line(
            (screen_width() / 2.0) + (screen_width() * (i as f32) / 30.0),
            screen_height() / 2.0 + Y_STEP + (Y_STEP / 2.0),
            (screen_width() / 2.0) + (screen_width() * (i as f32) / 30.0),
            screen_height() / 2.0 + (Y_STEP / 2.0),
            THICKNESS,
            DARKGRAY,
        );

        draw_line(
            (screen_width() / 2.0) + (screen_width() * (i as f32) / 30.0),
            screen_height() / 2.0 + Y_STEP + (Y_STEP / 2.0),
            (screen_width() / 2.0) + (screen_width() * (i as f32) / 30.0),
            screen_height() / 2.0 + (Y_STEP * 2.0) + (Y_STEP / 2.0),
            THICKNESS,
            DARKGRAY,
        );
    }

    draw_line(
        (screen_width() / 2.0) + (screen_width() * 13.0 / 30.0),
        screen_height() / 2.0 - (Y_STEP / 2.0),
        (screen_width() / 2.0) + (screen_width() * 13.0 / 30.0),
        screen_height() / 2.0 + (Y_STEP / 2.0),
        THICKNESS,
        LIGHTGRAY,
    );

    draw_line(
        (screen_width() / 2.0) + (screen_width() * 13.0 / 30.0),
        screen_height() / 2.0 + Y_STEP + (Y_STEP / 2.0),
        (screen_width() / 2.0) + (screen_width() * 13.0 / 30.0),
        screen_height() / 2.0 + (Y_STEP / 2.0),
        THICKNESS,
        LIGHTGRAY,
    );

    draw_line(
        screen_width() / 2.0,
        screen_height() / 2.0 + (Y_STEP / 2.0),
        screen_width(),
        screen_height() / 2.0 + (Y_STEP / 2.0),
        THICKNESS,
        DARKGRAY,
    );

    for i in 4..=7 {
        draw_line(
            (screen_width() / 2.0) + (screen_width() * (i as f32) / 30.0),
            screen_height() / 2.0 + Y_STEP + (Y_STEP / 2.0),
            (screen_width() / 2.0) + (screen_width() * (i as f32) / 30.0),
            screen_height() / 2.0 + (Y_STEP * 2.0) + (Y_STEP / 2.0),
            THICKNESS,
            LIGHTGRAY,
        );
    }
}
