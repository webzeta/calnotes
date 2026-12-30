use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ThemeKind {
    Apple,
    NeoBrutalism,
    Material3,
    Glassmorphism,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum EventCategory {
    Work,
    Study,
    Personal,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CalendarEvent {
    pub id: String,
    pub day: u32,
    pub time: String,
    pub title: String,
    pub category: EventCategory,
    pub updated_at: i64,
    pub deleted: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Note {
    pub id: String,
    pub day: u32,
    pub title: String,
    pub tag: String,
    pub pinned: bool,
    pub body: String,
    pub updated_at: i64,
    pub deleted: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppData {
    pub theme: ThemeKind,
    pub dark_mode: bool,
    pub selected_day: u32,
    pub events: Vec<CalendarEvent>,
    pub notes: Vec<Note>,
}

impl Default for AppData {
    fn default() -> Self {
        Self {
            theme: ThemeKind::Apple,
            dark_mode: false,
            selected_day: 30,
            events: vec![CalendarEvent {
                id: "e1".into(),
                day: 30,
                time: "14:00".into(),
                title: "Build CalNotes Pure Rust".into(),
                category: EventCategory::Work,
                updated_at: 1,
                deleted: false,
            }],
            notes: vec![Note {
                id: "n1".into(),
                day: 30,
                title: "Arsitektur ala ArtCraft".into(),
                tag: "rust".into(),
                pinned: true,
                body: "Pure Rust UI pakai egui + wgpu (tanpa Electron/WebView). Satu codebase untuk Desktop, Android, dan Web WASM.".into(),
                updated_at: 1,
                deleted: false,
            }],
        }
    }
}
