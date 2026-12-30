# CalNotes — Pure Rust Edition (Arsitektur ala ArtCraft)

Versi **100% pure Rust** yang meniru stack inti **ArtCraft**: **`egui` + `wgpu` (`eframe`)** tanpa Electron, tanpa Chromium, tanpa JavaScript.

## Jalanin di Desktop (Linux / Windows / macOS)
```bash
cargo run --release
```

## Jalanin di Android
Sama seperti pendekatan komunitas `artcraft-android`, crate ini sudah menyiapkan `android_main` (`cdylib`) untuk dihubungkan ke `cargo-ndk` / `android-activity`. Untuk kebutuhan harian HP yang lebih mulus (IME keyboard Indonesia, smooth scroll, copy-paste), versi **Tauri v2** tetap lebih praktis.
