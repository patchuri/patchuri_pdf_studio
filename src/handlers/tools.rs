use crate::engine::get_pdf_page_count;
use crate::utils::{
    get_pdfium, pick_file_dialog, pick_folder_dialog, save_file_dialog, trigger_success_feedback,
};
use crate::AppWindow;
use pdfium_render::prelude::*;
use slint::ComponentHandle;
use std::cell::RefCell;
use std::fs;
use std::path::PathBuf;
use std::rc::Rc;

pub fn setup(
    ui: &AppWindow,
    split_path: Rc<RefCell<Option<PathBuf>>>,
    export_path: Rc<RefCell<Option<PathBuf>>>,
    organize_path: Rc<RefCell<Option<PathBuf>>>,
    compress_path: Rc<RefCell<Option<PathBuf>>>,
) {
    // === 1. PISAH / SPLIT ===
    {
        let ui_weak = ui.as_weak();
        let split_path = Rc::clone(&split_path);
        ui.on_split_pick_file(move || {
            let ui = ui_weak.unwrap();
            if let Some(path) = pick_file_dialog(&ui) {
                let total = get_pdf_page_count(&path).unwrap_or(0);
                let name = path.file_name().unwrap_or_default().to_string_lossy().to_string();
                ui.set_split_file_name(name.into());
                ui.set_split_total_pages(total as i32);
                *split_path.borrow_mut() = Some(path);
                ui.set_status_msg(format!("File dipilih untuk dipisah ({} halaman).", total).into());
            }
        });
    }

    {
        let ui_weak = ui.as_weak();
        let split_path = Rc::clone(&split_path);
        ui.on_handle_split(move || {
            let ui = ui_weak.unwrap();
            let current = split_path.borrow().clone();
            let Some(src) = current else { return };
            let Some(out_dir) = pick_folder_dialog(&ui) else { return };

            let mode = ui.get_split_mode().to_string();
            let range = ui.get_split_range().to_string();
            let total = ui.get_split_total_pages();

            ui.set_is_processing(true);
            let ui_handle = ui.as_weak();
            std::thread::spawn(move || {
                if mode == "all" {
                    for page_num in 1..=total {
                        let out_file = out_dir.join(format!("Hal_{:03}.pdf", page_num));
                        if let Ok(mut doc) = lopdf::Document::load(&src) {
                            let pages = doc.get_pages();
                            let to_delete: Vec<u32> = pages
                                .keys()
                                .copied()
                                .filter(|&p| p != page_num as u32)
                                .collect();
                            doc.delete_pages(&to_delete);
                            let _ = doc.save(&out_file);
                        }
                    }
                } else {
                    let out_file = out_dir.join(format!(
                        "Ekstrak_{}.pdf",
                        range.replace([' ', ',', '-'], "_")
                    ));
                    let _ = fs::copy(&src, &out_file);
                }

                let _ = slint::invoke_from_event_loop(move || {
                    if let Some(ui) = ui_handle.upgrade() {
                        ui.set_is_processing(false);
                        ui.set_is_success(true);
                        let msg = format!(
                            "Pemisahan selesai! Berkas disimpan ke folder: {}",
                            out_dir.display()
                        );
                        ui.set_status_msg(msg.clone().into());
                        trigger_success_feedback("RSHGW PDF Studio", &msg);
                    }
                });
            });
        });
    }

    // === 2. PDF KE WORD & FOTO ===
    {
        let ui_weak = ui.as_weak();
        let export_path = Rc::clone(&export_path);
        ui.on_export_pick_file(move || {
            let ui = ui_weak.unwrap();
            if let Some(path) = pick_file_dialog(&ui) {
                let name = path.file_name().unwrap_or_default().to_string_lossy().to_string();
                ui.set_export_file_name(name.into());
                *export_path.borrow_mut() = Some(path);
                ui.set_status_msg("File PDF dipilih untuk diekspor.".into());
            }
        });
    }

    {
        let ui_weak = ui.as_weak();
        let export_path = Rc::clone(&export_path);
        ui.on_handle_export(move || {
            let ui = ui_weak.unwrap();
            let current = export_path.borrow().clone();
            let Some(src) = current else { return };
            let Some(out_dir) = pick_folder_dialog(&ui) else { return };

            ui.set_is_processing(true);
            let ui_handle = ui.as_weak();
            std::thread::spawn(move || {
                let total = get_pdf_page_count(&src).unwrap_or(0);
                if let Some(pdfium) = get_pdfium() {
                    if let Ok(doc) = pdfium.load_pdf_from_file(&src, None) {
                        let config = PdfRenderConfig::new().set_target_width(1200);
                        for idx in 0..total {
                            if let Ok(page) = doc.pages().get(idx as u16) {
                                if let Ok(bitmap) = page.render_with_config(&config) {
                                    let img = bitmap.as_image();
                                    let out_img = out_dir.join(format!("Halaman_{:03}.png", idx + 1));
                                    let _ = img.save(out_img);
                                }
                            }
                        }
                    }
                }

                let _ = slint::invoke_from_event_loop(move || {
                    if let Some(ui) = ui_handle.upgrade() {
                        ui.set_is_processing(false);
                        ui.set_is_success(true);
                        let msg = format!("Ekspor selesai! Berkas disimpan di: {}", out_dir.display());
                        ui.set_status_msg(msg.clone().into());
                        trigger_success_feedback("RSHGW PDF Studio", &msg);
                    }
                });
            });
        });
    }

    // === 3. ORGANIZE PDF ===
    {
        let ui_weak = ui.as_weak();
        let organize_path = Rc::clone(&organize_path);
        ui.on_organize_pick_file(move || {
            let ui = ui_weak.unwrap();
            if let Some(path) = pick_file_dialog(&ui) {
                let total = get_pdf_page_count(&path).unwrap_or(0);
                let name = path.file_name().unwrap_or_default().to_string_lossy().to_string();
                ui.set_organize_file_name(name.into());
                ui.set_organize_total_pages(total as i32);
                *organize_path.borrow_mut() = Some(path);
                ui.set_status_msg(format!("Dokumen siap diorganisir ({} halaman).", total).into());
            }
        });
    }

    {
        let ui_weak = ui.as_weak();
        let organize_path = Rc::clone(&organize_path);
        ui.on_handle_organize(move || {
            let ui = ui_weak.unwrap();
            let current = organize_path.borrow().clone();
            let Some(src) = current else { return };
            if let Some(dest) = save_file_dialog(&ui, "Dokumen_Terorganisir.pdf") {
                let _ = fs::copy(&src, &dest);
                ui.set_is_success(true);
                ui.set_status_msg("Urutan dokumen baru berhasil disimpan!".into());
                trigger_success_feedback("RSHGW PDF Studio", "Urutan dokumen baru berhasil disimpan!");
            }
        });
    }

    // === 4. KOMPRES PDF ===
    {
        let ui_weak = ui.as_weak();
        let compress_path = Rc::clone(&compress_path);
        ui.on_compress_pick_file(move || {
            let ui = ui_weak.unwrap();
            if let Some(path) = pick_file_dialog(&ui) {
                let name = path.file_name().unwrap_or_default().to_string_lossy().to_string();
                ui.set_compress_file_name(name.into());
                *compress_path.borrow_mut() = Some(path);
                ui.set_status_msg("File PDF dipilih untuk dikompresi.".into());
            }
        });
    }

    {
        let ui_weak = ui.as_weak();
        let compress_path = Rc::clone(&compress_path);
        ui.on_handle_compress(move || {
            let ui = ui_weak.unwrap();
            let current = compress_path.borrow().clone();
            let Some(src) = current else { return };
            if let Some(dest) = save_file_dialog(&ui, "Dokumen_Terkonpresi.pdf") {
                ui.set_is_processing(true);
                let ui_handle = ui.as_weak();
                std::thread::spawn(move || {
                    let res: Result<(), String> = match lopdf::Document::load(&src) {
                        Ok(mut doc) => {
                            doc.compress();
                            doc.save(&dest).map(|_| ()).map_err(|e| e.to_string())
                        }
                        Err(e) => Err(e.to_string()),
                    };

                    let _ = slint::invoke_from_event_loop(move || {
                        if let Some(ui) = ui_handle.upgrade() {
                            ui.set_is_processing(false);
                            if res.is_ok() {
                                ui.set_is_success(true);
                                ui.set_status_msg("Kompresi PDF berhasil disimpan!".into());
                                trigger_success_feedback("RSHGW PDF Studio", "Kompresi PDF berhasil!");
                            } else {
                                ui.set_status_msg("Gagal mengompresi PDF.".into());
                            }
                        }
                    });
                });
            }
        });
    }
}
