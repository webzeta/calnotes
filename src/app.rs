use calnotes_shared::{AppData, CalendarEvent, EventCategory, Note, ThemeKind};
use egui::{Color32, FontId, Margin, RichText, Rounding, Stroke, TextStyle, Vec2, Visuals};

#[derive(PartialEq, Eq, Clone, Copy)]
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

    fn accent(&self) -> Color32 {
        match self.data.theme {
            ThemeKind::Apple => Color32::from_rgb(0, 122, 255),
            ThemeKind::NeoBrutalism => Color32::from_rgb(255, 92, 56),
            ThemeKind::Material3 => Color32::from_rgb(103, 80, 164),
            ThemeKind::Glassmorphism => Color32::from_rgb(15, 76, 129),
        }
    }

    fn card_fill(&self) -> Color32 {
        if self.data.dark_mode {
            Color32::from_rgba_unmultiplied(255, 255, 255, 16)
        } else {
            Color32::from_rgba_unmultiplied(0, 0, 0, 12)
        }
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
                visuals.widgets.noninteractive.rounding = Rounding::same(12.0);
                visuals.widgets.inactive.rounding = Rounding::same(10.0);
                visuals.widgets.active.rounding = Rounding::same(10.0);
                visuals.selection.bg_fill = Color32::from_rgb(0, 122, 255);
            }
            ThemeKind::NeoBrutalism => {
                visuals.panel_fill = if self.data.dark_mode {
                    Color32::from_rgb(24, 24, 27)
                } else {
                    Color32::from_rgb(255, 248, 231)
                };
                let stroke = Stroke::new(
                    2.0_f32,
                    if self.data.dark_mode {
                        Color32::WHITE
                    } else {
                        Color32::from_rgb(17, 17, 17)
                    },
                );
                visuals.widgets.inactive.bg_stroke = stroke;
                visuals.widgets.hovered.bg_stroke = stroke;
                visuals.widgets.inactive.rounding = Rounding::same(4.0);
                visuals.selection.bg_fill = Color32::from_rgb(255, 92, 56);
            }
            ThemeKind::Material3 => {
                visuals.panel_fill = if self.data.dark_mode {
                    Color32::from_rgb(20, 18, 24)
                } else {
                    Color32::from_rgb(244, 240, 250)
                };
                visuals.widgets.inactive.rounding = Rounding::same(20.0);
                visuals.widgets.active.rounding = Rounding::same(20.0);
                visuals.selection.bg_fill = Color32::from_rgb(79, 55, 139);
            }
            ThemeKind::Glassmorphism => {
                visuals.panel_fill = if self.data.dark_mode {
                    Color32::from_rgba_unmultiplied(15, 23, 36, 230)
                } else {
                    Color32::from_rgba_unmultiplied(221, 231, 240, 240)
                };
                visuals.widgets.inactive.rounding = Rounding::same(14.0);
                visuals.selection.bg_fill = Color32::from_rgb(15, 76, 129);
            }
        }
        ctx.set_visuals(visuals);

        // Skala font ramah HP + spacing lega
        ctx.style_mut(|style| {
            style.text_styles.insert(
                TextStyle::Heading,
                FontId::proportional(26.0),
            );
            style
                .text_styles
                .insert(TextStyle::Body, FontId::proportional(17.0));
            style
                .text_styles
                .insert(TextStyle::Button, FontId::proportional(17.0));
            style
                .text_styles
                .insert(TextStyle::Small, FontId::proportional(14.0));
            style.spacing.item_spacing = Vec2::new(8.0, 10.0);
            style.spacing.button_padding = Vec2::new(14.0, 10.0);
        });
    }

}

fn big_button(
    ui: &mut egui::Ui,
    accent: Color32,
    text: &str,
) -> egui::Response {
    let width = ui.available_width();
    ui.add_sized(
        [width, 52.0],
        egui::Button::new(
            RichText::new(text)
                .size(18.0)
                .strong()
                .color(Color32::WHITE),
        )
        .fill(accent)
        .rounding(Rounding::same(14.0)),
    )
}

fn full_input(
    ui: &mut egui::Ui,
    value: &mut String,
    hint: &str,
) -> egui::Response {
    let width = ui.available_width();
    ui.add_sized(
        [width, 48.0],
        egui::TextEdit::singleline(value)
            .hint_text(hint)
            .desired_width(width),
    )
}

impl eframe::App for CalNotesApp {
    fn save(&mut self, storage: &mut dyn eframe::Storage) {
        if let Ok(json) = serde_json::to_string(&self.data) {
            storage.set_string("calnotes_data", json);
        }
    }

    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.apply_theme(ctx);
        let accent = self.accent();
        let card_fill = self.card_fill();

        // Header: padding atas besar supaya tidak ketimpa status bar Android
        egui::TopBottomPanel::top("top_bar")
            .frame(
                egui::Frame::side_top_panel(&ctx.style()).inner_margin(Margin {
                    left: 16.0,
                    right: 16.0,
                    top: 40.0,
                    bottom: 10.0,
                }),
            )
            .show(ctx, |ui| {
                ui.label(RichText::new("CalNotes").size(28.0).strong());
                ui.label(
                    RichText::new("Kalender & catatan, pure Rust")
                        .size(14.0)
                        .weak(),
                );
            });

        // Navigasi bawah besar ramah sentuh
        egui::TopBottomPanel::bottom("bottom_nav")
            .frame(
                egui::Frame::side_top_panel(&ctx.style()).inner_margin(Margin {
                    left: 12.0,
                    right: 12.0,
                    top: 8.0,
                    bottom: 20.0,
                }),
            )
            .show(ctx, |ui| {
                let tabs = [
                    (Tab::Calendar, "Kalender"),
                    (Tab::Notes, "Catatan"),
                    (Tab::Settings, "Tema"),
                ];
                ui.columns(3, |cols| {
                    for (i, (tab, label)) in tabs.iter().enumerate() {
                        let selected = self.tab == *tab;
                        let text = if selected {
                            RichText::new(*label)
                                .size(17.0)
                                .strong()
                                .color(Color32::WHITE)
                        } else {
                            RichText::new(*label).size(17.0)
                        };
                        let mut button = egui::Button::new(text)
                            .rounding(Rounding::same(14.0));
                        if selected {
                            button = button.fill(accent);
                        }
                        let width = cols[i].available_width();
                        if cols[i].add_sized([width, 56.0], button).clicked() {
                            self.tab = *tab;
                        }
                    }
                });
            });

        egui::CentralPanel::default()
            .frame(
                egui::Frame::central_panel(&ctx.style())
                    .inner_margin(Margin::symmetric(16.0, 12.0)),
            )
            .show(ctx, |ui| {
                egui::ScrollArea::vertical().show(ui, |ui| match self.tab {
                    Tab::Calendar => {
                        ui.label(
                            RichText::new("Desember 2026").size(24.0).strong(),
                        );
                        ui.add_space(4.0);

                        // Grid kalender memenuhi lebar layar: 7 kolom sama lebar
                        let spacing = 6.0;
                        let cell_w =
                            ((ui.available_width() - spacing * 6.0) / 7.0)
                                .max(36.0);
                        egui::Grid::new("cal_grid")
                            .spacing(Vec2::splat(spacing))
                            .min_col_width(cell_w)
                            .show(ui, |ui| {
                                for h in
                                    ["Sen", "Sel", "Rab", "Kam", "Jum", "Sab", "Min"]
                                {
                                    ui.vertical_centered(|ui| {
                                        ui.label(
                                            RichText::new(h)
                                                .size(14.0)
                                                .strong()
                                                .weak(),
                                        );
                                    });
                                }
                                ui.end_row();
                                // 1 Des 2026 = Selasa (1 sel kosong di awal)
                                ui.label("");
                                for day in 1..=31u32 {
                                    let selected =
                                        self.data.selected_day == day;
                                    let has_event =
                                        self.data.events.iter().any(|e| {
                                            !e.deleted && e.day == day
                                        });
                                    let label = if has_event {
                                        format!("{day}\n•")
                                    } else {
                                        format!("{day}")
                                    };
                                    let text = if selected {
                                        RichText::new(label)
                                            .size(17.0)
                                            .strong()
                                            .color(Color32::WHITE)
                                    } else {
                                        RichText::new(label).size(17.0)
                                    };
                                    let mut button = egui::Button::new(text)
                                        .rounding(Rounding::same(12.0));
                                    if selected {
                                        button = button.fill(accent);
                                    } else if day == 30 {
                                        // penanda hari ini
                                        button = button.stroke(Stroke::new(
                                            1.5_f32, accent,
                                        ));
                                    }
                                    if ui
                                        .add_sized([cell_w, 48.0], button)
                                        .clicked()
                                    {
                                        self.data.selected_day = day;
                                    }
                                    if (day + 1) % 7 == 0 {
                                        ui.end_row();
                                    }
                                }
                            });

                        ui.add_space(16.0);
                        ui.label(
                            RichText::new(format!(
                                "Agenda {} Des 2026",
                                self.data.selected_day
                            ))
                            .size(20.0)
                            .strong(),
                        );
                        ui.add_space(4.0);

                        let todays: Vec<(String, String, String)> = self
                            .data
                            .events
                            .iter()
                            .filter(|e| {
                                !e.deleted && e.day == self.data.selected_day
                            })
                            .map(|e| {
                                (e.id.clone(), e.time.clone(), e.title.clone())
                            })
                            .collect();
                        if todays.is_empty() {
                            ui.label(
                                RichText::new(
                                    "Belum ada agenda di tanggal ini.",
                                )
                                .weak(),
                            );
                        }
                        let mut del_id = None;
                        for (id, time, title) in &todays {
                            egui::Frame::none()
                                .fill(card_fill)
                                .rounding(Rounding::same(14.0))
                                .inner_margin(Margin::symmetric(14.0, 12.0))
                                .show(ui, |ui| {
                                    ui.set_min_width(ui.available_width());
                                    ui.horizontal(|ui| {
                                        ui.vertical(|ui| {
                                            ui.label(
                                                RichText::new(time)
                                                    .size(14.0)
                                                    .strong()
                                                    .color(accent),
                                            );
                                            ui.label(
                                                RichText::new(title)
                                                    .size(18.0)
                                                    .strong(),
                                            );
                                        });
                                        ui.with_layout(
                                            egui::Layout::right_to_left(
                                                egui::Align::Center,
                                            ),
                                            |ui| {
                                                if ui
                                                    .add_sized(
                                                        [44.0, 44.0],
                                                        egui::Button::new(
                                                            RichText::new("×")
                                                                .size(20.0),
                                                        )
                                                        .rounding(
                                                            Rounding::same(
                                                                12.0,
                                                            ),
                                                        ),
                                                    )
                                                    .clicked()
                                                {
                                                    del_id =
                                                        Some(id.clone());
                                                }
                                            },
                                        );
                                    });
                                });
                            ui.add_space(2.0);
                        }
                        if let Some(id) = del_id {
                            if let Some(e) =
                                self.data.events.iter_mut().find(|x| x.id == id)
                            {
                                e.deleted = true;
                            }
                        }

                        // Form tambah event: bertumpuk vertikal, full-width
                        ui.add_space(14.0);
                        ui.label(
                            RichText::new("Tambah Agenda")
                                .size(20.0)
                                .strong(),
                        );
                        full_input(
                            ui,
                            &mut self.new_event_title,
                            "Judul agenda, mis. Belajar Rust",
                        );
                        full_input(
                            ui,
                            &mut self.new_event_time,
                            "Jam, mis. 09:00",
                        );
                        if big_button(ui, accent, "+ Tambah Agenda").clicked()
                            && !self.new_event_title.trim().is_empty()
                        {
                            self.data.events.push(CalendarEvent {
                                id: format!(
                                    "e-{}",
                                    chrono::Utc::now().timestamp_millis()
                                ),
                                day: self.data.selected_day,
                                time: self
                                    .new_event_time
                                    .trim()
                                    .to_string(),
                                title: self
                                    .new_event_title
                                    .trim()
                                    .to_string(),
                                category: EventCategory::Work,
                                updated_at: chrono::Utc::now()
                                    .timestamp_millis(),
                                deleted: false,
                            });
                            self.new_event_title.clear();
                        }
                        ui.add_space(16.0);
                    }
                    Tab::Notes => {
                        ui.label(
                            RichText::new("Catatan").size(24.0).strong(),
                        );
                        ui.add_space(4.0);
                        full_input(
                            ui,
                            &mut self.search,
                            "Cari catatan…",
                        );
                        ui.add_space(6.0);

                        let q = self.search.to_lowercase();
                        let notes: Vec<(String, String, u32, String)> = self
                            .data
                            .notes
                            .iter()
                            .filter(|n| {
                                !n.deleted
                                    && (q.is_empty()
                                        || n.title
                                            .to_lowercase()
                                            .contains(&q)
                                        || n.body.to_lowercase().contains(&q))
                            })
                            .map(|n| {
                                (
                                    n.title.clone(),
                                    n.tag.clone(),
                                    n.day,
                                    n.body.clone(),
                                )
                            })
                            .collect();
                        if notes.is_empty() {
                            ui.label(
                                RichText::new("Tidak ada catatan.")
                                    .weak(),
                            );
                        }
                        for (title, tag, day, body) in &notes {
                            egui::Frame::none()
                                .fill(card_fill)
                                .rounding(Rounding::same(14.0))
                                .inner_margin(Margin::symmetric(14.0, 12.0))
                                .show(ui, |ui| {
                                    ui.set_min_width(ui.available_width());
                                    ui.label(
                                        RichText::new(title)
                                            .size(18.0)
                                            .strong(),
                                    );
                                    ui.label(
                                        RichText::new(format!(
                                            "#{tag} · {day} Des 2026"
                                        ))
                                        .size(14.0)
                                        .weak(),
                                    );
                                    ui.label(
                                        RichText::new(body).size(16.0),
                                    );
                                });
                            ui.add_space(2.0);
                        }

                        ui.add_space(14.0);
                        ui.label(
                            RichText::new("Tulis Catatan Baru")
                                .size(20.0)
                                .strong(),
                        );
                        full_input(
                            ui,
                            &mut self.new_note_title,
                            "Judul catatan",
                        );
                        full_input(
                            ui,
                            &mut self.new_note_tag,
                            "Tag, mis. rust",
                        );
                        let width = ui.available_width();
                        ui.add_sized(
                            [width, 110.0],
                            egui::TextEdit::multiline(
                                &mut self.new_note_body,
                            )
                            .hint_text("Isi catatan…")
                            .desired_width(width)
                            .desired_rows(4),
                        );
                        if big_button(ui, accent, "Simpan Catatan").clicked()
                            && !self.new_note_title.trim().is_empty()
                        {
                            self.data.notes.insert(
                                0,
                                Note {
                                    id: format!(
                                        "n-{}",
                                        chrono::Utc::now()
                                            .timestamp_millis()
                                    ),
                                    day: self.data.selected_day,
                                    title: self
                                        .new_note_title
                                        .trim()
                                        .to_string(),
                                    tag: self
                                        .new_note_tag
                                        .trim()
                                        .to_string(),
                                    pinned: false,
                                    body: self
                                        .new_note_body
                                        .trim()
                                        .to_string(),
                                    updated_at: chrono::Utc::now()
                                        .timestamp_millis(),
                                    deleted: false,
                                },
                            );
                            self.new_note_title.clear();
                            self.new_note_body.clear();
                        }
                        ui.add_space(16.0);
                    }
                    Tab::Settings => {
                        ui.label(
                            RichText::new("Tema & Tampilan")
                                .size(24.0)
                                .strong(),
                        );
                        ui.add_space(6.0);
                        let themes = [
                            (ThemeKind::Apple, "Apple HIG"),
                            (ThemeKind::NeoBrutalism, "Neo-Brutalism"),
                            (ThemeKind::Material3, "Material 3 Expressive"),
                            (ThemeKind::Glassmorphism, "Glassmorphism"),
                        ];
                        for (kind, label) in themes {
                            let selected = self.data.theme == kind;
                            let text = if selected {
                                RichText::new(format!("✓  {label}"))
                                    .size(18.0)
                                    .strong()
                                    .color(Color32::WHITE)
                            } else {
                                RichText::new(label).size(18.0)
                            };
                            let mut button = egui::Button::new(text)
                                .rounding(Rounding::same(14.0));
                            if selected {
                                button = button.fill(accent);
                            }
                            let width = ui.available_width();
                            if ui
                                .add_sized([width, 60.0], button)
                                .clicked()
                            {
                                self.data.theme = kind;
                            }
                        }
                        ui.add_space(10.0);
                        let dark_label = if self.data.dark_mode {
                            "Mode Gelap: Nyala"
                        } else {
                            "Mode Gelap: Mati"
                        };
                        let width = ui.available_width();
                        if ui
                            .add_sized(
                                [width, 60.0],
                                egui::Button::new(
                                    RichText::new(dark_label).size(18.0),
                                )
                                .rounding(Rounding::same(14.0)),
                            )
                            .clicked()
                        {
                            self.data.dark_mode = !self.data.dark_mode;
                        }
                        ui.add_space(16.0);
                    }
                });
            });
    }
}
