use egui_code_editor::{self, ColorTheme};
use egui_macroquad::egui;

pub struct Editor {
    pub code: String,
    pub cur_pos: usize,
}

impl Editor {
    pub fn new() -> Self {
        Self { code: String::new(), cur_pos: 0 }
    }

    pub fn insert_text(&mut self, char_idx: usize, ch: char) {
        let byte_idx =
            self.code.char_indices().nth(char_idx).map(|(b, _)| b).unwrap_or(self.code.len());

        self.code.insert(byte_idx, ch);
        self.cur_pos += 1;
    }

    pub fn draw(&mut self) {
        egui_macroquad::ui(|ctx| {
            let left_half = ctx.screen_rect().width() / 2.0;

            egui::SidePanel::left("Editor").exact_width(left_half).resizable(false).show(
                ctx,
                |ui| {
                    ctx.input_mut(|i| {
                        i.events.retain(|e| {
                            !matches!(e, egui::Event::Text(_) | egui::Event::Key { .. })
                        })
                    });

                    let font_size = 14.0;
                    let rows = (ui.available_height()
                        / ui.fonts(|f| f.row_height(&egui::FontId::monospace(font_size))))
                    .floor() as usize;

                    let code_editor = egui_code_editor::CodeEditor::default()
                        .id_source("Code Editor")
                        .with_fontsize(font_size)
                        .with_rows(rows)
                        // .with_theme(ColorTheme::AYU)
                        .show(ui, &mut self.code);
                    if let Some(range) = code_editor.state.cursor.char_range() {
                        self.cur_pos = range.primary.index;
                    }
                },
            );
        })
    }
}
