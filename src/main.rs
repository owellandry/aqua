#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")] // ocultar consola en Windows al lanzar

use eframe::egui;

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([800.0, 600.0])
            .with_title("Mi Editor de Código"),
        ..Default::default()
    };

    eframe::run_native(
        "Mi Editor de Código",
        options,
        Box::new(|_cc| Ok(Box::<CodeEditor>::default())),
    )
}

struct CodeEditor {
    code: String,
}

impl Default for CodeEditor {
    fn default() -> Self {
        Self {
            code: "// Escribe tu código aquí...\nfn main() {\n    println!(\"Hola mundo\");\n}\n".to_owned(),
        }
    }
}

impl eframe::App for CodeEditor {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        // Barra de menú superior
        egui::TopBottomPanel::top("top_panel").show(ctx, |ui| {
            egui::menu::bar(ui, |ui| {
                ui.menu_button("Archivo", |ui| {
                    if ui.button("Nuevo").clicked() {
                        self.code.clear();
                        ui.close_menu();
                    }
                    if ui.button("Salir").clicked() {
                        ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                    }
                });
                ui.menu_button("Ayuda", |ui| {
                    if ui.button("Acerca de").clicked() {
                        // Aquí podremos añadir un modal de 'Acerca de' más adelante
                        ui.close_menu();
                    }
                });
            });
        });

        // Panel central con el área de texto
        egui::CentralPanel::default().show(ctx, |ui| {
            egui::ScrollArea::vertical().show(ui, |ui| {
                ui.add(
                    egui::TextEdit::multiline(&mut self.code)
                        .font(egui::TextStyle::Monospace) // Fuente monoespaciada ideal para código
                        .code_editor() // Habilita comportamiento de editor (tabuladores, etc.)
                        .lock_focus(true) // Mantiene el foco al escribir
                        .desired_width(f32::INFINITY)
                        .desired_rows(30), // Tamaño inicial
                );
            });
        });
    }
}
