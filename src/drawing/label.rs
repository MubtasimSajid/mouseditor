use macroquad::prelude::*;

const Y_STEP: f32 = 100.0;

pub fn draw() {
    let rows = [
        [
            "`", "1", "2", "3", "4", "5", "6", "7", "8", "9", "0", "-", "+", "B", "H",
        ],
        [
            "T", "q", "w", "e", "r", "t", "y", "u", "i", "o", "p", "[", "]", "\\", "E",
        ],
        [
            "C", "a", "s", "d", "f", "g", "h", "j", "k", "l", ";", "'", "E", " ", "U",
        ],
        [
            "S", "z", "x", "c", "v", "b", "n", "m", ",", ".", ".", "/", "S", " ", "D",
        ],
        [
            "C", "S", "A", " ", " ", " ", " ", " ", "D", "A", "C", "R", "D", "U", "L",
        ],
    ];

    for i in 1..=15 {
        draw_text(
            rows[0][i - 1],
            screen_width() / 2.0
                + (screen_width() / 60.0)
                + (screen_width() * ((i - 1) as f32) / 30.0),
            screen_height() / 2.0 - (Y_STEP * 2.0),
            35.0,
            BLACK,
        );

        draw_text(
            rows[1][i - 1],
            screen_width() / 2.0
                + (screen_width() / 60.0)
                + (screen_width() * ((i - 1) as f32) / 30.0),
            screen_height() / 2.0 - Y_STEP,
            35.0,
            BLACK,
        );

        draw_text(
            rows[2][i - 1],
            screen_width() / 2.0
                + (screen_width() / 60.0)
                + (screen_width() * ((i - 1) as f32) / 30.0),
            screen_height() / 2.0,
            35.0,
            BLACK,
        );

        draw_text(
            rows[3][i - 1],
            screen_width() / 2.0
                + (screen_width() / 60.0)
                + (screen_width() * ((i - 1) as f32) / 30.0),
            screen_height() / 2.0 + Y_STEP,
            35.0,
            BLACK,
        );

        draw_text(
            rows[4][i - 1],
            screen_width() / 2.0
                + (screen_width() / 60.0)
                + (screen_width() * ((i - 1) as f32) / 30.0),
            screen_height() / 2.0 + (Y_STEP * 2.0),
            35.0,
            BLACK,
        );
    }
}
