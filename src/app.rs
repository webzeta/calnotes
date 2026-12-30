use calnotes_shared::{AppData, CalendarEvent, EventCategory, Note, ThemeKind};
use egui::{Color32, CornerRadius, Margin, RichText, Stroke, Vec2, Visuals};

#[derive(PartialEq, Eq)]
enum Tab {
    Calendar,
    Notes,
    Settings,
}

pub struct CalNotesApp {
    pub data: AppData,
    tab: Tab,
    new_event_title: String,
    new_event_time: String,
    new_note_title: String,
    new_note_tag: String,
    new_note_body: String,
    search: String,
}

impl Default for CalNotesApp {
    fn default() -> Self {
        Self {
            data: AppData::default(),
            tab: Tab::Calendar,
            new_event_title: String::new(),
            new_event_time: "09:00".into(),
            new_note_title: String::new(),
            new_note_tag: "rust".into(),
            new_note_body: String::new(),
            search: String::new(),
        }
    }
}

impl CalNotesApp {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        if let Some(storage) = cc.storage {
            if let Some(json) = storage.get_string("calnotes_data") {
                if let Ok(data) = serde_json::from_str::<AppData>(&json) {
                    return Self {
                        data,
                        ..Default::default()
                    };
                }
            }
        }
        Self::default()
    }

    fn apply_theme(&self, ctx: &egui::Context) {
        let mut visuals = if self.data.dark_mode {
            Visuals::dark()
        } else {
            Visuals::light()
        };

        match self.data.theme {
            ThemeKind::Apple => {
                visuals.panel_fill = if self.data.dark_mode {
                    Color32::from_rgb(28, 28, 30)
                } else {
                    Color32::from_rgb(242, 242, 247)
                };
                visuals.widgets.noninteractive.rounding = CornerRadius::same(12);
                visuals.widgets.inactive.rounding = CornerRadius::same(10);
                visuals.widgets.active.rounding = CornerRadius::same(10);
                visuals.selection.bg_fill = Color32::from_rgb(0, 122, 255);
            }
            ThemeKind::NeoBrutalism => {
                visuals.panel_fill = if self.data.dark_mode {
                    Color32::from_rgb(24, 24, 27)
                } else {
                    Color32::from_rgb(255, 248, 231)
                };
                let stroke = Stroke::new(2.0, if self.data.dark_mode { Color32::WHITE } else { Color32::from_rgb(17, 17, 17) });
                visuals.widgets.inactive.bg_stroke = stroke;
                visuals.widgets.hovered.bg_stroke = stroke;
                visuals.widgets.inactive.rounding = CornerRadius::same(4);
                visuals.selection.bg_fill = Color32::from_rgb(255, 92, 56);
            }
            ThemeKind::Material3 => {
                visuals.panel_fill = if self.data.dark_mode {
                    Color32::from_rgb(20, 18, 24)
                } else {
                    Color32::from_rgb(244, 240, 250)
                };
                visuals.widgets.inactive.rounding = CornerRadius::same(20);
                visuals.widgets.active.rounding = CornerRadius::same(20);
                visuals.selection.bg_fill = Color32::from_rgb(79, 55, 139);
            }
            ThemeKind::Glassmorphism => {
                visuals.panel_fill = if self.data.dark_mode {
                    Color32::from_rgba_unmultiplied(15, 23, 36, 230)
                } else {
                    Color32::from_rgba_unmultiplied(221, 231, 240, 240)
                };
                visuals.widgets.inactive.rounding = CornerRadius::same(14);
                visuals.selection.bg_fill = Color32::from_rgb(15, 76, 129);
            }
        }
        ctx.set_visuals(visuals);
    }
}

impl eframe::App for CalNotesApp {
    fn save(&mut self, storage: &mut dyn eframe::Storage) {
        if let Ok(json) = serde_json::to_string(&self.data) {
            storage.set_string("calnotes_data", json);
        }
    }

    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.apply_theme(ctx);

        // Top Navigation Bar
        egui::TopBottomPanel::top("top_bar")
            .frame(egui::Frame::side_top_panel(&ctx.style()).inner_margin(Margin::symmetric(12, 10)))
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.heading(RichText::new("CalNotes").strong());
                    ui.separator();
                    ui.selectable_value(&mut self.tab, Tab::Calendar, "Calendar");
                    ui.selectable_value(&mut self.tab, Tab::Notes, "Notes");
                    ui.selectable_value(&mut self.tab, Tab::Settings, "Tema");
                });
            });

        egui::CentralPanel::default().show(ctx, |ui| {
            egui::ScrollArea::vertical().show(ui, |ui| match self.tab {
                Tab::Calendar => {
                    ui.heading("Desember 2026");
                    ui.add_space(6.0);
                    egui::Grid::new("cal_grid").spacing(Vec2::splat(6.0)).show(ui, |ui| {
                        for h in ["Sen", "Sel", "Rab", "Kam", "Jum", "Sab", "Min"] {
                            ui.label(RichText::new(h).small().weak());
                        }
                        ui.end_row();
                        // 1 Des 2026 = Selasa (1 leading empty)
                        ui.label("");
                        for day in 1..=31u32 {
                            let selected = self.data.selected_day == day;
                            if ui.selectable_label(selected, format!("{day}")).clicked() {
                                self.data.selected_day = day;
                            }
                            if (day + 1) % 7 == 0 {
                                ui.end_row();
                            }
                        }
                    });

                    ui.add_space(12.0);
                    ui.separator();
                    ui.label(RichText::new(format!("Agenda {} Des 2026", self.data.selected_day)).strong());
                    ui.add_space(6.0);

                    let mut del_id = None;
                    for ev in self.data.events.iter().filter(|e| !e.deleted && e.day == self.data.selected_day) {
                        ui.group(|ui| {
                            ui.horizontal(|ui| {
                                ui.label(RichText::new(&ev.time).weak());
                                ui.label(RichText::new(&ev.title).strong());
                                if ui.button("×").clicked() {
                                    del_id = Some(ev.id.clone());
                                }
                            });
                        });
                    }
                    if let Some(id) = del_id {
                        if let Some(e) = self.data.events.iter_mut().find(|x| x.id == id) {
                            e.deleted = true;
                        }
                    }

                    ui.add_space(8.0);
                    ui.horizontal(|ui| {
                        ui.text_edit_singleline(&mut self.new_event_title);
                        ui.add_sized([60.0, 22.0], egui::TextEdit::singleline(&mut self.new_event_time));
                        if ui.button("+ Event").clicked() && !self.new_event_title.trim().is_empty() {
                            self.data.events.push(CalendarEvent {
                                id: format!("e-{}", chrono::Utc::now().timestamp_millis()),
                                day: self.data.selected_day,
                                time: self.new_event_time.trim().to_string(),
                                title: self.new_event_title.trim().to_string(),
                                category: EventCategory::Work,
                                updated_at: chrono::Utc::now().timestamp_millis(),
                                deleted: false,
                            });
                            self.new_event_title.clear();
                        }
                    });
                }
                Tab::Notes => {
                    ui.horizontal(|ui| {
                        ui.label("Cari:");
                        ui.text_edit_singleline(&mut self.search);
                    });
                    ui.add_space(6.0);
                    let q = self.search.to_lowercase();
                    for n in self.data.notes.iter().filter(|n| !n.deleted && (q.is_empty() || n.title.to_lowercase().contains(&q) || n.body.to_lowercase().contains(&q))) {
                        ui.group(|ui| {
                            ui.label(RichText::new(format!("{} (#{} · {} Des)", n.title, n.tag, n.day)).strong());
                            ui.label(&n.body);
                        });
                    }

                    ui.add_space(10.0);
                    ui.separator();
                    ui.label(RichText::new("Tulis Catatan Baru").strong());
                    ui.text_edit_singleline(&mut self.new_note_title);
                    ui.text_edit_singleline(&mut self.new_note_tag);
                    ui.text_edit_multiline(&mut self.new_note_body);
                    if ui.button("Simpan Catatan").clicked() && !self.new_note_title.trim().is_empty() {
                        self.data.notes.insert(
                            0,
                            Note {
                                id: format!("n-{}", chrono::Utc::now().timestamp_millis()),
                                day: self.data.selected_day,
                                title: self.new_note_title.trim().to_string(),
                                tag: self.new_note_tag.trim().to_string(),
                                pinned: false,
                                body: self.new_note_body.trim().to_string(),
                                updated_at: chrono::Utc::now().timestamp_millis(),
                                deleted: false,
                            },
                        );
                        self.new_note_title.clear();
                        self.new_note_body.clear();
                    }
                }
                Tab::Settings => {
                    ui.heading("Tema & Tampilan");
                    ui.add_space(6.0);
                    ui.radio_value(&mut self.data.theme, ThemeKind::Apple, "Apple HIG (Default)");
                    ui.radio_value(&mut self.data.theme, ThemeKind::NeoBrutalism, "Neo-Brutalism");
                    ui.radio_value(&mut self.data.theme, ThemeKind::Material3, "Material 3 Expressive");
                    ui.radio_value(&mut self.data.theme, ThemeKind::Glassmorphism, "Glassmorphism");
                    ui.add_space(8.0);
                    ui.checkbox(&mut self.data.dark_mode, "Mode Gelap (Dark Mode)");
                }
            });
        });
    }
}
