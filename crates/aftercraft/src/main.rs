mod vmouse;

use aftercraft_core::{Comp, Project};
use eframe::egui::{self, Color32, Pos2, Rect, Sense, Stroke, Vec2};
use vmouse::VirtualMouse;

struct AftercraftApp {
    project: Project,
    comp_idx: usize,
    sel_layer: Option<usize>,
    time: f64,
    playing: bool,
    script: String,
    log: String,
    show_console: bool,
    vmouse: VirtualMouse,
}

impl Default for AftercraftApp {
    fn default() -> Self {
        let mut app = Self {
            project: Project::default(),
            comp_idx: 0,
            sel_layer: None,
            time: 0.0,
            playing: false,
            script: include_str!("../../../examples/hello.jsx").to_string(),
            log: String::new(),
            show_console: true,
            vmouse: VirtualMouse::default(),
        };
        app.run_script();
        app
    }
}

impl AftercraftApp {
    fn run_script(&mut self) {
        match aftercraft_jsx::run_script(&self.script) {
            Ok(r) => {
                self.project = r.project;
                self.log = r.logs.join("\n");
                self.comp_idx = 0;
                self.sel_layer = None;
                self.time = 0.0;
            }
            Err(e) => self.log = format!("Error: {e}"),
        }
    }
}

fn draw_viewer(ui: &mut egui::Ui, comp: &Comp, time: f64, sel: Option<usize>) {
    let avail = ui.available_size();
    let (_resp, painter) = ui.allocate_painter(avail, Sense::hover());
    let area = painter.clip_rect();
    let scale = (area.width() / comp.width as f32)
        .min(area.height() / comp.height as f32)
        * 0.95;
    let size = Vec2::new(comp.width as f32, comp.height as f32) * scale;
    let origin = area.center() - size / 2.0;
    painter.rect_filled(Rect::from_min_size(origin, size), 0.0, Color32::BLACK);

    // AE layer index 1 is on top, so draw from the bottom up.
    for (i, l) in comp.layers.iter().enumerate().rev() {
        if time < l.in_point || time > l.out_point {
            continue;
        }
        let p = l.position.at(time);
        let a = (l.opacity.at(time) / 100.0).clamp(0.0, 1.0);
        let c = Color32::from_rgba_unmultiplied(
            (l.color[0] * 255.0) as u8,
            (l.color[1] * 255.0) as u8,
            (l.color[2] * 255.0) as u8,
            (a * 255.0) as u8,
        );
        let ls = Vec2::new(l.size[0], l.size[1]) * scale;
        let center = origin + Vec2::new(p[0], p[1]) * scale;
        let r = Rect::from_center_size(center, ls);
        painter.rect_filled(r, 0.0, c);
        if sel == Some(i) {
            painter.rect_stroke(r, 0.0, Stroke::new(1.5, Color32::LIGHT_BLUE));
        }
    }
}

impl eframe::App for AftercraftApp {
    fn raw_input_hook(&mut self, ctx: &egui::Context, raw_input: &mut egui::RawInput) {
        self.vmouse.inject(raw_input);
        if self.vmouse.is_busy() {
            ctx.request_repaint();
        }
    }

    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        let comp = self.project.comps.get(self.comp_idx).cloned();

        if self.playing {
            if let Some(c) = &comp {
                self.time += ctx.input(|i| i.unstable_dt) as f64;
                if self.time > c.duration {
                    self.time = 0.0;
                }
                ctx.request_repaint();
            }
        }

        egui::TopBottomPanel::top("menu").show(ctx, |ui| {
            egui::menu::bar(ui, |ui| {
                ui.menu_button("File", |ui| {
                    if ui.button("Run example script").clicked() {
                        self.run_script();
                        ui.close_menu();
                    }
                });
                ui.menu_button("Window", |ui| {
                    ui.checkbox(&mut self.show_console, "Script Console");
                });
                ui.label("Aftercraft 0.1");
            });
        });

        egui::TopBottomPanel::bottom("timeline")
            .resizable(true)
            .min_height(140.0)
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    if ui.button(if self.playing { "Pause" } else { "Play" }).clicked() {
                        self.playing = !self.playing;
                    }
                    if let Some(c) = &comp {
                        ui.add(egui::Slider::new(&mut self.time, 0.0..=c.duration).text("sec"));
                        ui.label(format!("frame {}", (self.time * c.fps).round() as i64));
                    }
                });
                ui.separator();
                if let Some(c) = &comp {
                    for (i, l) in c.layers.iter().enumerate() {
                        ui.horizontal(|ui| {
                            if ui
                                .selectable_label(self.sel_layer == Some(i), format!("{} {}", i + 1, l.name))
                                .clicked()
                            {
                                self.sel_layer = Some(i);
                            }
                            let (r, p) = ui.allocate_painter(
                                Vec2::new(ui.available_width(), 18.0),
                                Sense::hover(),
                            );
                            p.rect_filled(r.rect, 2.0, Color32::from_gray(35));
                            let x_of = |t: f64| {
                                r.rect.left() + (t / c.duration) as f32 * r.rect.width()
                            };
                            for k in &l.position.keys {
                                let x = x_of(k.time);
                                p.circle_filled(Pos2::new(x, r.rect.center().y), 4.0, Color32::YELLOW);
                            }
                            let px = x_of(self.time);
                            p.line_segment(
                                [Pos2::new(px, r.rect.top()), Pos2::new(px, r.rect.bottom())],
                                Stroke::new(1.0, Color32::LIGHT_BLUE),
                            );
                        });
                    }
                }
            });

        egui::SidePanel::left("project").default_width(200.0).show(ctx, |ui| {
            ui.heading("Project");
            for (i, c) in self.project.comps.iter().enumerate() {
                if ui.selectable_label(self.comp_idx == i, &c.name).clicked() {
                    self.comp_idx = i;
                }
            }
        });

        egui::SidePanel::right("props").default_width(220.0).show(ctx, |ui| {
            ui.heading("Properties");
            if let (Some(c), Some(i)) = (&comp, self.sel_layer) {
                if let Some(l) = c.layers.get(i) {
                    ui.label(&l.name);
                    let p = l.position.at(self.time);
                    ui.label(format!("Position: {:.1}, {:.1}", p[0], p[1]));
                    ui.label(format!("Opacity: {:.0}%", l.opacity.at(self.time)));
                    ui.label(format!("Size: {} x {}", l.size[0], l.size[1]));
                }
            } else {
                ui.label("Select a layer");
            }
        });

        egui::CentralPanel::default().show(ctx, |ui| {
            if let Some(c) = &comp {
                draw_viewer(ui, c, self.time, self.sel_layer);
            } else {
                ui.label("No composition. Run a script.");
            }
        });

        if self.show_console {
            let mut open = self.show_console;
            egui::Window::new("Script Console").open(&mut open).show(ctx, |ui| {
                egui::ScrollArea::vertical().max_height(220.0).show(ui, |ui| {
                    ui.add(
                        egui::TextEdit::multiline(&mut self.script)
                            .code_editor()
                            .desired_rows(10)
                            .desired_width(f32::INFINITY),
                    );
                });
                if ui.button("Run").clicked() {
                    self.run_script();
                }
                ui.monospace(&self.log);
            });
            self.show_console = open;
        }
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([1400.0, 850.0]),
        ..Default::default()
    };
    eframe::run_native(
        "Aftercraft",
        options,
        Box::new(|_cc| Ok(Box::new(AftercraftApp::default()))),
    )
}

#[cfg(target_arch = "wasm32")]
fn main() {
    use eframe::wasm_bindgen::JsCast as _;
    wasm_bindgen_futures::spawn_local(async {
        let document = eframe::web_sys::window()
            .expect("no window")
            .document()
            .expect("no document");
        let canvas = document
            .get_element_by_id("aftercraft_canvas")
            .expect("canvas missing")
            .dyn_into::<eframe::web_sys::HtmlCanvasElement>()
            .expect("not a canvas");
        let _ = eframe::WebRunner::new()
            .start(
                canvas,
                eframe::WebOptions::default(),
                Box::new(|_cc| Ok(Box::new(AftercraftApp::default()))),
            )
            .await;
    });
}
