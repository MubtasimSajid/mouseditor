use egui_code_editor;
use egui_macroquad::egui;

pub struct Editor {
    code: String,
}

impl Editor {
    pub fn new() -> Self {
        Self { code: String::new() }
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
                    ui.heading("Editor");

                    let font_size = 14.0;
                    let rows = (ui.available_height()
                        / ui.fonts(|f| f.row_height(&egui::FontId::monospace(font_size))))
                    .floor() as usize;

                    egui_code_editor::CodeEditor::default()
                        .id_source("Code Editor")
                        .with_fontsize(font_size)
                        .with_rows(rows)
                        .show(ui, &mut self.code);
                },
            );
        })
    }
}
