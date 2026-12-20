use crate::engine::{add_text_watermark, delete_pdf_page, rotate_pdf_page};
use crate::utils::{
    get_window_state, pick_file_dialog, refresh_editor_view, render_pdf_page_to_slint_image,
    restore_window_state, save_file_dialog, trigger_success_feedback,
};
use crate::AppWindow;
use slint::ComponentHandle;
use std::cell::RefCell;
use std::fs;
use std::path::PathBuf;
use std::rc::Rc;

fn next_temp_pdf(current: &PathBuf) -> PathBuf {
    let temp_a = std::env::temp_dir().join("patchx_edit_a.pdf");
    let temp_b = std::env::temp_dir().join("patchx_edit_b.pdf");
    if current == &temp_a {
        temp_b
    } else {
        temp_a
    }
}

pub fn setup(ui: &AppWindow, edit_path: Rc<RefCell<Option<PathBuf>>>) {
    // 1. Open PDF
    {
        let ui_weak = ui.as_weak();
        let edit_path = Rc::clone(&edit_path);
        ui.on_open_edit_pdf(move || {
            let ui = ui_weak.unwrap();
            let (was_max, was_full) = get_window_state(&ui);
            if let Some(path) = pick_file_dialog(&ui) {
                ui.set_is_processing(true);
                refresh_editor_view(&ui, &path, 1);
                *edit_path.borrow_mut() = Some(path);
                ui.set_has_edit_file(true);
                ui.set_zoom_percent(100);
                ui.set_is_success(false);
                ui.set_is_processing(false);
                ui.set_status_msg(
                    format!("Dokumen dimuat ({} halaman).", ui.get_total_pages()).into(),
                );
                restore_window_state(&ui, was_max, was_full);
            }
        });
    }

    // 2. Change Preview Page
    {
        let ui_weak = ui.as_weak();
        let edit_path = Rc::clone(&edit_path);
        ui.on_change_preview_page(move |new_page| {
            let ui = ui_weak.unwrap();
            if let Some(ref path) = *edit_path.borrow() {
                if let Some(img) = render_pdf_page_to_slint_image(path, new_page as u32) {
                    ui.set_preview_image(img);
                    ui.set_preview_page(new_page);
                    ui.set_target_page_str(new_page.to_string().into());
                }
            }
        });
    }

    // 3. Zoom In
    {
        let ui_weak = ui.as_weak();
        ui.on_zoom_in(move || {
            let ui = ui_weak.unwrap();
            let next_zoom = (ui.get_zoom_percent() + 15).min(200);
            ui.set_zoom_percent(next_zoom);
        });
    }

    // 4. Zoom Out
    {
        let ui_weak = ui.as_weak();
        ui.on_zoom_out(move || {
            let ui = ui_weak.unwrap();
            let next_zoom = (ui.get_zoom_percent() - 15).max(50);
            ui.set_zoom_percent(next_zoom);
        });
    }

    // 5. Canvas Clicked
    {
        let ui_weak = ui.as_weak();
        ui.on_canvas_clicked(move |norm_x, norm_y| {
            let ui = ui_weak.unwrap();
            let pdf_x = (norm_x * 595.0).round() as i32;
            let pdf_y = ((1.0 - norm_y) * 842.0).round() as i32;
            ui.set_watermark_x(pdf_x.to_string().into());
            ui.set_watermark_y(pdf_y.to_string().into());
            ui.set_status_msg(
                format!("Posisi teks dipilih di koordinat X: {}, Y: {}", pdf_x, pdf_y).into(),
            );
        });
    }

    // 6. Apply Rotate
    {
        let ui_weak = ui.as_weak();
        let edit_path = Rc::clone(&edit_path);
        ui.on_apply_rotate(move |angle| {
            let ui = ui_weak.unwrap();
            let current = edit_path.borrow().clone();
            let Some(src) = current else { return };

            let target: u32 = ui
                .get_target_page_str()
                .trim()
                .parse()
                .unwrap_or(ui.get_preview_page() as u32);
            let temp_out = next_temp_pdf(&src);

            ui.set_is_processing(true);
            if rotate_pdf_page(&src, &temp_out, target, angle as i64).is_ok() {
                let page_now = ui.get_preview_page() as u32;
                refresh_editor_view(&ui, &temp_out, page_now);
                *edit_path.borrow_mut() = Some(temp_out);
                ui.set_status_msg("Rotasi halaman berhasil diterapkan.".into());
            } else {
                ui.set_status_msg("Gagal memutar halaman PDF.".into());
            }
            ui.set_is_processing(false);
        });
    }

    // 7. Apply Delete Page
    {
        let ui_weak = ui.as_weak();
        let edit_path = Rc::clone(&edit_path);
        ui.on_apply_delete_page(move || {
            let ui = ui_weak.unwrap();
            let current = edit_path.borrow().clone();
            let Some(src) = current else { return };

            let target = ui.get_preview_page() as u32;
            let temp_out = next_temp_pdf(&src);

            ui.set_is_processing(true);
            match delete_pdf_page(&src, &temp_out, target) {
                Ok(_) => {
                    refresh_editor_view(&ui, &temp_out, target);
                    *edit_path.borrow_mut() = Some(temp_out);
                    ui.set_status_msg(
                        format!(
                            "Halaman {} dihapus. Sisa {} halaman.",
                            target,
                            ui.get_total_pages()
                        )
                        .into(),
                    );
                }
                Err(e) => ui.set_status_msg(format!("Gagal: {}", e).into()),
            }
            ui.set_is_processing(false);
        });
    }

    // 8. Apply Watermark / Stempel
    {
        let ui_weak = ui.as_weak();
        let edit_path = Rc::clone(&edit_path);
        ui.on_apply_watermark(move || {
            let ui = ui_weak.unwrap();
            let current = edit_path.borrow().clone();
            let Some(src) = current else { return };

            let text = ui.get_watermark_text().to_string();
            if text.trim().is_empty() {
                ui.set_is_success(false);
                ui.set_status_msg("Teks stempel tidak boleh kosong.".into());
                return;
            }
            let target: u32 = ui
                .get_target_page_str()
                .trim()
                .parse()
                .unwrap_or(ui.get_preview_page() as u32);
            let px: f32 = ui.get_watermark_x().trim().parse().unwrap_or(50.0);
            let py: f32 = ui.get_watermark_y().trim().parse().unwrap_or(50.0);
            let font_size: f32 = ui.get_watermark_font_size().trim().parse().unwrap_or(18.0);
            let color_rgb = match ui.get_watermark_color().as_str() {
                "black" => (0.06, 0.09, 0.16),
                "blue" => (0.15, 0.39, 0.92),
                "green" => (0.09, 0.64, 0.29),
                _ => (0.86, 0.15, 0.15),
            };
            let temp_out = next_temp_pdf(&src);

            ui.set_is_processing(true);
            match add_text_watermark(
                &src,
                &temp_out,
                &text,
                target,
                px,
                py,
                font_size,
                color_rgb,
            ) {
                Ok(_) => {
                    let page_now = ui.get_preview_page() as u32;
                    refresh_editor_view(&ui, &temp_out, page_now);
                    *edit_path.borrow_mut() = Some(temp_out);
                    ui.set_is_success(true);
                    ui.set_status_msg("Teks/stempel berhasil disisipkan ke PDF.".into());
                }
                Err(e) => {
                    ui.set_is_success(false);
                    ui.set_status_msg(format!("Gagal menyisipkan teks: {}", e).into());
                }
            }
            ui.set_is_processing(false);
        });
    }

    // 9. Save Edited PDF
    {
        let ui_weak = ui.as_weak();
        let edit_path = Rc::clone(&edit_path);
        ui.on_save_edited_pdf(move || {
            let ui = ui_weak.unwrap();
            let current = edit_path.borrow().clone();
            let Some(src) = current else { return };

            if let Some(dest) = save_file_dialog(&ui, "Dokumen_Diedit.pdf") {
                if fs::copy(&src, &dest).is_ok() {
                    ui.set_is_success(true);
                    ui.set_status_msg("Hasil edit PDF berhasil disimpan!".into());
                    trigger_success_feedback(
                        "PatchX PDF Studio",
                        "Hasil edit PDF berhasil disimpan!",
                    );
                }
            }
        });
    }

    // 10. Open HTML Editor in Default Browser
    {
        let ui_weak = ui.as_weak();
        ui.on_open_in_browser(move || {
            let ui = ui_weak.unwrap();
            let mut candidates: Vec<PathBuf> = Vec::new();
            if let Ok(exe) = std::env::current_exe() {
                if let Some(dir) = exe.parent() {
                    candidates.push(dir.join("patch_editor.html"));
                    candidates.push(dir.join("assets").join("patch_editor.html"));
                }
            }
            if let Ok(cwd) = std::env::current_dir() {
                candidates.push(cwd.join("assets").join("patch_editor.html"));
                candidates.push(cwd.join("patch_editor.html"));
            }
            if let Some(manifest_dir) = option_env!("CARGO_MANIFEST_DIR") {
                candidates.push(
                    PathBuf::from(manifest_dir)
                        .join("assets")
                        .join("patch_editor.html"),
                );
            }

            if let Some(found) = candidates.into_iter().find(|p| p.exists()) {
                let path_str = found
                    .to_string_lossy()
                    .trim_start_matches(r"\\?\")
                    .to_string();
                let opened = if cfg!(target_os = "windows") {
                    std::process::Command::new("explorer.exe")
                        .arg(&path_str)
                        .spawn()
                        .is_ok()
                } else if cfg!(target_os = "macos") {
                    std::process::Command::new("open")
                        .arg(&path_str)
                        .spawn()
                        .is_ok()
                } else {
                    std::process::Command::new("xdg-open")
                        .arg(&path_str)
                        .spawn()
                        .is_ok()
                };

                if opened {
                    ui.set_is_success(true);
                    ui.set_status_msg("Membuka patch_editor.html di browser...".into());
                } else {
                    ui.set_is_success(false);
                    ui.set_status_msg("Gagal membuka browser default untuk patch_editor.html.".into());
                }
            } else {
                ui.set_is_success(false);
                ui.set_status_msg(
                    "File patch_editor.html tidak ditemukan. Letakkan di folder assets/patch_editor.html.".into(),
                );
            }
        });
    }
}
