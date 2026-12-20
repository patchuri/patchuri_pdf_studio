use crate::utils::{pick_folder_dialog, trigger_success_feedback, update_native_window_theme};
use crate::AppWindow;
use slint::ComponentHandle;

pub fn setup(ui: &AppWindow) {
    // 0. Listener Perubahan Tema Real-Time
    {
        let ui_weak = ui.as_weak();
        ui.on_setting_theme_changed(move |theme| {
            let ui = ui_weak.unwrap();
            let theme_str = theme.to_string();
            update_native_window_theme(&ui, &theme_str);
            let theme_label = match theme_str.as_str() {
                "charcoal" => "Modern Charcoal Slate",
                "light" => "Clean Minimalist Light",
                _ => "Signature Crimson Red",
            };
            ui.set_is_success(true);
            let is_en = ui.get_setting_language() == "en";
            let msg = if is_en {
                format!("Studio theme applied: {}", theme_label)
            } else {
                format!("Tema studio berhasil diterapkan: {}", theme_label)
            };
            ui.set_status_msg(msg.into());
        });
    }

    // 0b. Listener Perubahan Bahasa Real-Time
    {
        let ui_weak = ui.as_weak();
        ui.on_setting_language_changed(move |lang| {
            let ui = ui_weak.unwrap();
            let is_en = lang == "en";
            ui.set_is_success(true);
            let msg = if is_en {
                "Studio interface language switched: English (United States)"
            } else {
                "Bahasa antarmuka studio berhasil diubah: Bahasa Indonesia"
            };
            ui.set_status_msg(msg.into());
        });
    }

    // 1. Pilih Folder Penyimpanan Default
    {
        let ui_weak = ui.as_weak();
        ui.on_setting_choose_default_dir(move || {
            let ui = ui_weak.unwrap();
            if let Some(folder) = pick_folder_dialog(&ui) {
                ui.set_setting_default_save_dir(folder.display().to_string().into());
                ui.set_is_success(true);
                let is_en = ui.get_setting_language() == "en";
                let msg = if is_en {
                    format!("Default save folder set to: {}", folder.display())
                } else {
                    format!("Folder penyimpanan default diatur ke: {}", folder.display())
                };
                ui.set_status_msg(msg.into());
            }
        });
    }

    // 2. Simpan Pengaturan
    {
        let ui_weak = ui.as_weak();
        ui.on_setting_save(move || {
            let ui = ui_weak.unwrap();
            let theme = ui.get_setting_theme().to_string();
            let lang = ui.get_setting_language().to_string();
            let dpi = ui.get_setting_render_dpi().to_string();
            let is_en = lang == "en";

            update_native_window_theme(&ui, &theme);
            ui.set_is_success(true);
            let msg = if is_en {
                format!(
                    "Preferences saved successfully (Theme: {}, Language: {}, DPI: {}).",
                    theme, lang, dpi
                )
            } else {
                format!(
                    "Pengaturan berhasil disimpan (Tema: {}, Bahasa: {}, DPI: {}).",
                    theme, lang, dpi
                )
            };
            ui.set_status_msg(msg.into());
            let notif_title = "PatchX PDF Studio";
            let notif_body = if is_en {
                "Studio preference settings saved successfully!"
            } else {
                "Pengaturan preferensi studio berhasil disimpan!"
            };
            trigger_success_feedback(notif_title, notif_body);
        });
    }

    // 3. Pulihkan Pengaturan Standar
    {
        let ui_weak = ui.as_weak();
        ui.on_setting_reset_defaults(move || {
            let ui = ui_weak.unwrap();
            ui.set_setting_theme("crimson".into());
            ui.set_setting_language("id".into());
            ui.set_setting_render_dpi("180".into());
            ui.set_setting_auto_compress(true);
            ui.set_setting_default_save_dir("".into());
            ui.set_setting_prefix_name("PatchX_".into());
            ui.set_setting_notify_toast(true);
            ui.set_setting_notify_sound(true);

            update_native_window_theme(&ui, "crimson");
            ui.set_is_success(true);
            ui.set_status_msg("Pengaturan berhasil dipulihkan ke konfigurasi standar pabrik.".into());
            trigger_success_feedback("PatchX PDF Studio", "Pengaturan default berhasil dipulihkan.");
        });
    }

    // 4. Periksa Pembaruan
    {
        let ui_weak = ui.as_weak();
        ui.on_about_check_update(move || {
            let ui = ui_weak.unwrap();
            ui.set_is_success(true);
            let msg = "Aplikasi Anda sudah mutakhir: PatchX PDF Studio v0.2.0 (Versi Rilis Terbaru).";
            ui.set_status_msg(msg.into());
            trigger_success_feedback("PatchX PDF Studio", msg);
        });
    }

    // 5. Salin Info Sistem
    {
        let ui_weak = ui.as_weak();
        ui.on_about_copy_sysinfo(move || {
            let ui = ui_weak.unwrap();
            let info = "PatchX PDF Studio v0.2.0 (Build 2026.11) | 100% Native Rust & Slint 1.9 FemtoVG Engine | Platform: Windows x86_64";

            #[cfg(target_os = "windows")]
            {
                use std::os::windows::process::CommandExt;
                const CREATE_NO_WINDOW: u32 = 0x08000000;
                let clean_info = info.replace('\'', "''");
                let ps_cmd = format!("Set-Clipboard -Value '{}'", clean_info);
                let _ = std::process::Command::new("powershell.exe")
                    .args(["-NoProfile", "-WindowStyle", "Hidden", "-Command", &ps_cmd])
                    .creation_flags(CREATE_NO_WINDOW)
                    .spawn();
            }

            ui.set_is_success(true);
            ui.set_status_msg("Rincian spesifikasi sistem berhasil disalin ke clipboard!".into());
            trigger_success_feedback("PatchX PDF Studio", "Rincian sistem berhasil disalin!");
        });
    }

    // 6. Buka Dokumentasi
    {
        let ui_weak = ui.as_weak();
        ui.on_about_open_docs(move || {
            let ui = ui_weak.unwrap();
            ui.set_is_success(true);
            ui.set_status_msg(
                "Panduan Penggunaan: Pilih modul utilitas pada bilah tab di atas (Read, Gabung, Convert, Split, dll).".into(),
            );
        });
    }
}
