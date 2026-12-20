use crate::engine::converter::convert_pdf_to_docx;
use crate::engine::get_pdf_page_count;
use crate::utils::{
    get_pdfium, pick_file_dialog, pick_folder_dialog, render_pdf_page_to_slint_image,
    render_pdf_page_with_rotation_to_slint_image, save_file_dialog, trigger_success_feedback,
};
use crate::AppWindow;
use lopdf::dictionary;
use pdfium_render::prelude::*;
use slint::ComponentHandle;
use std::cell::RefCell;
use std::fs;
use std::path::{Path, PathBuf};
use std::rc::Rc;

pub fn parse_page_ranges(range_str: &str, max_pages: u32) -> Vec<u32> {
    let mut pages = std::collections::BTreeSet::new();
    for part in range_str.split(',') {
        let part = part.trim();
        if part.is_empty() {
            continue;
        }
        if let Some((start_s, end_s)) = part.split_once('-') {
            if let (Ok(s), Ok(e)) = (start_s.trim().parse::<u32>(), end_s.trim().parse::<u32>()) {
                let (start, end) = if s <= e { (s, e) } else { (e, s) };
                for p in start..=end.min(max_pages) {
                    if p >= 1 {
                        pages.insert(p);
                    }
                }
            }
        } else if let Ok(p) = part.parse::<u32>() {
            if p >= 1 && p <= max_pages {
                pages.insert(p);
            }
        }
    }
    pages.into_iter().collect()
}

pub fn load_split_file(ui: &AppWindow, path: PathBuf, split_path: &Rc<RefCell<Option<PathBuf>>>) {
    let total = get_pdf_page_count(&path).unwrap_or(0);
    let name = path.file_name().unwrap_or_default().to_string_lossy().to_string();
    let size_kb = std::fs::metadata(&path).map(|m| m.len() / 1024).unwrap_or(0);

    ui.set_split_file_name(name.into());
    ui.set_split_file_path(path.display().to_string().into());
    ui.set_split_file_size(format!("{} KB", size_kb).into());
    ui.set_split_total_pages(total as i32);
    ui.set_split_preview_page(1);
    ui.set_split_range(format!("1-{}", total).into());

    if let Some(img) = render_pdf_page_to_slint_image(&path, 1) {
        ui.set_split_preview_image(img);
        ui.set_split_has_preview(true);
    } else {
        ui.set_split_has_preview(false);
    }

    *split_path.borrow_mut() = Some(path);
    ui.set_is_success(false);
    ui.set_status_msg(
        format!(
            "File dipilih untuk dipisah ({} halaman | {} KB).",
            total, size_kb
        )
        .into(),
    );
}

pub fn load_export_file(ui: &AppWindow, path: PathBuf, export_path: &Rc<RefCell<Option<PathBuf>>>) {
    let total = get_pdf_page_count(&path).unwrap_or(0);
    let name = path.file_name().unwrap_or_default().to_string_lossy().to_string();
    let size_kb = std::fs::metadata(&path).map(|m| m.len() / 1024).unwrap_or(0);

    ui.set_export_file_name(name.into());
    ui.set_export_file_path(path.display().to_string().into());
    ui.set_export_file_size(format!("{} KB", size_kb).into());
    ui.set_export_total_pages(total as i32);
    ui.set_export_preview_page(1);

    if let Some(img) = render_pdf_page_to_slint_image(&path, 1) {
        ui.set_export_preview_image(img);
        ui.set_export_has_preview(true);
    } else {
        ui.set_export_has_preview(false);
    }

    *export_path.borrow_mut() = Some(path);
    ui.set_is_success(false);
    ui.set_status_msg(
        format!("File PDF dipilih untuk diekspor ({} halaman | {} KB).", total, size_kb).into(),
    );
}

pub fn load_compress_file(ui: &AppWindow, path: PathBuf, compress_path: &Rc<RefCell<Option<PathBuf>>>) {
    let total = get_pdf_page_count(&path).unwrap_or(0);
    let name = path.file_name().unwrap_or_default().to_string_lossy().to_string();
    let size_kb = std::fs::metadata(&path).map(|m| m.len() / 1024).unwrap_or(0);

    ui.set_compress_file_name(name.into());
    ui.set_compress_file_path(path.display().to_string().into());
    ui.set_compress_file_size(format!("{} KB", size_kb).into());
    ui.set_compress_total_pages(total as i32);
    ui.set_compress_preview_page(1);

    if let Some(img) = render_pdf_page_to_slint_image(&path, 1) {
        ui.set_compress_preview_image(img);
        ui.set_compress_has_preview(true);
    } else {
        ui.set_compress_has_preview(false);
    }

    *compress_path.borrow_mut() = Some(path);
    ui.set_is_success(false);
    ui.set_status_msg(
        format!("File PDF dipilih untuk dikompresi ({} halaman | {} KB).", total, size_kb).into(),
    );
}

pub fn update_organize_ui(
    ui: &AppWindow,
    path: &Path,
    pages: &[(u32, i64)],
    current_pos_1_based: usize,
    is_modified: bool,
) {
    let total = pages.len();
    if total == 0 {
        ui.set_organize_total_pages(0);
        ui.set_organize_preview_page(0);
        ui.set_organize_has_preview(false);
        ui.set_organize_page_info("Tidak ada lembar halaman aktif.".into());
        ui.set_organize_is_modified(true);
        return;
    }

    let pos = current_pos_1_based.clamp(1, total);
    let (orig_page, rot) = pages[pos - 1];

    ui.set_organize_total_pages(total as i32);
    ui.set_organize_preview_page(pos as i32);
    ui.set_organize_is_modified(is_modified);

    let rot_norm = rot.rem_euclid(360);
    let rot_str = if rot_norm != 0 {
        format!(" | Rotasi: +{}°", rot_norm)
    } else {
        String::new()
    };
    ui.set_organize_page_info(
        format!("Halaman Asli: {} (Posisi: {}/{}){}", orig_page, pos, total, rot_str).into(),
    );

    if let Some(img) = render_pdf_page_with_rotation_to_slint_image(path, orig_page, rot) {
        ui.set_organize_preview_image(img);
        ui.set_organize_has_preview(true);
    }
}

pub fn reorder_and_save_pdf(
    src: &Path,
    dest: &Path,
    pages_plan: &[(u32, i64)],
) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let mut doc = lopdf::Document::load(src)?;
    let orig_pages = doc.get_pages();

    let pages_id = doc.new_object_id();
    let mut kids = Vec::new();

    for &(orig_p, rot_delta) in pages_plan {
        if let Some(&page_id) = orig_pages.get(&orig_p) {
            if let Ok(lopdf::Object::Dictionary(ref mut dict)) = doc.get_object_mut(page_id) {
                dict.set("Parent", pages_id);
                if rot_delta != 0 {
                    let cur_rot = dict
                        .get(b"Rotate")
                        .ok()
                        .and_then(|o| o.as_i64().ok())
                        .unwrap_or(0);
                    let new_rot = (cur_rot + rot_delta).rem_euclid(360);
                    dict.set("Rotate", lopdf::Object::Integer(new_rot));
                }
            }
            kids.push(lopdf::Object::Reference(page_id));
        }
    }

    let kids_count = kids.len() as i64;
    let pages_dict = dictionary! {
        "Type" => "Pages",
        "Kids" => kids,
        "Count" => kids_count,
    };
    doc.objects.insert(pages_id, lopdf::Object::Dictionary(pages_dict));

    let catalog_id = doc.add_object(dictionary! {
        "Type" => "Catalog",
        "Pages" => pages_id,
    });
    doc.trailer.set("Root", catalog_id);

    doc.prune_objects();
    doc.delete_zero_length_streams();
    doc.renumber_objects();
    doc.compress();
    doc.save(dest)?;

    Ok(())
}

pub fn load_organize_file(
    ui: &AppWindow,
    path: PathBuf,
    organize_path: &Rc<RefCell<Option<PathBuf>>>,
    organize_pages: &Rc<RefCell<Vec<(u32, i64)>>>,
) {
    let total = get_pdf_page_count(&path).unwrap_or(0);
    let name = path.file_name().unwrap_or_default().to_string_lossy().to_string();
    let size_kb = std::fs::metadata(&path).map(|m| m.len() / 1024).unwrap_or(0);

    let pages: Vec<(u32, i64)> = (1..=(total as u32)).map(|p| (p, 0)).collect();
    *organize_pages.borrow_mut() = pages.clone();

    ui.set_organize_file_name(name.into());
    ui.set_organize_file_path(path.display().to_string().into());
    ui.set_organize_file_size(format!("{} KB", size_kb).into());
    ui.set_organize_total_pages(total as i32);
    ui.set_organize_preview_page(1);
    ui.set_organize_is_modified(false);
    ui.set_organize_page_info(format!("Halaman Asli: 1 (Posisi: 1/{})", total).into());

    if let Some(img) = render_pdf_page_to_slint_image(&path, 1) {
        ui.set_organize_preview_image(img);
        ui.set_organize_has_preview(true);
    } else {
        ui.set_organize_has_preview(false);
    }

    *organize_path.borrow_mut() = Some(path);
    ui.set_is_success(false);
    ui.set_status_msg(
        format!("File PDF siap diorganisir ({} halaman | {} KB).", total, size_kb).into(),
    );
}

pub fn setup(
    ui: &AppWindow,
    split_path: Rc<RefCell<Option<PathBuf>>>,
    export_path: Rc<RefCell<Option<PathBuf>>>,
    organize_path: Rc<RefCell<Option<PathBuf>>>,
    organize_pages: Rc<RefCell<Vec<(u32, i64)>>>,
    compress_path: Rc<RefCell<Option<PathBuf>>>,
) {
    // === 1. PISAH / SPLIT ===
    {
        let ui_weak = ui.as_weak();
        let split_path = Rc::clone(&split_path);
        ui.on_split_pick_file(move || {
            let ui = ui_weak.unwrap();
            if let Some(path) = pick_file_dialog(&ui) {
                load_split_file(&ui, path, &split_path);
            }
        });
    }

    {
        let ui_weak = ui.as_weak();
        let split_path = Rc::clone(&split_path);
        ui.on_split_change_page(move |page_num| {
            let ui = ui_weak.unwrap();
            if let Some(ref path) = *split_path.borrow() {
                if let Some(img) = render_pdf_page_to_slint_image(path, page_num as u32) {
                    ui.set_split_preview_image(img);
                    ui.set_split_preview_page(page_num);
                }
            }
        });
    }

    {
        let ui_weak = ui.as_weak();
        ui.on_split_preset_range(move |preset| {
            let ui = ui_weak.unwrap();
            let total = ui.get_split_total_pages();
            if total <= 0 {
                return;
            }
            match preset.as_str() {
                "all" => ui.set_split_range(format!("1-{}", total).into()),
                "odd" => {
                    let odds: Vec<String> = (1..=total).step_by(2).map(|p| p.to_string()).collect();
                    ui.set_split_range(odds.join(", ").into());
                }
                "even" => {
                    let evens: Vec<String> = (2..=total).step_by(2).map(|p| p.to_string()).collect();
                    ui.set_split_range(evens.join(", ").into());
                }
                "first5" => {
                    let end = total.min(5);
                    ui.set_split_range(format!("1-{}", end).into());
                }
                _ => {}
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
                    let target_pages = parse_page_ranges(&range, total as u32);
                    let out_file = out_dir.join(format!(
                        "Ekstrak_{}.pdf",
                        range.replace([' ', ',', '-', '/'], "_")
                    ));
                    if let Ok(mut doc) = lopdf::Document::load(&src) {
                        let all_pages: Vec<u32> = doc.get_pages().keys().copied().collect();
                        let to_delete: Vec<u32> = all_pages
                            .into_iter()
                            .filter(|p| !target_pages.contains(p))
                            .collect();
                        doc.delete_pages(&to_delete);
                        let _ = doc.save(&out_file);
                    }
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
                        trigger_success_feedback("PatchX PDF Studio", &msg);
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
                load_export_file(&ui, path, &export_path);
            }
        });
    }

    {
        let ui_weak = ui.as_weak();
        let export_path = Rc::clone(&export_path);
        ui.on_export_pick_folder(move || {
            let ui = ui_weak.unwrap();
            if let Some(folder) = pick_folder_dialog(&ui) {
                if let Ok(entries) = fs::read_dir(&folder) {
                    for entry in entries.flatten() {
                        let p = entry.path();
                        if p.is_file() && p.extension().map(|e| e.to_string_lossy().to_lowercase()) == Some("pdf".into()) {
                            load_export_file(&ui, p, &export_path);
                            return;
                        }
                    }
                }
                ui.set_status_msg("Tidak ditemukan file PDF di dalam folder tersebut.".into());
            }
        });
    }

    {
        let ui_weak = ui.as_weak();
        let export_path = Rc::clone(&export_path);
        ui.on_export_change_page(move |page_num| {
            let ui = ui_weak.unwrap();
            if let Some(ref path) = *export_path.borrow() {
                if let Some(img) = render_pdf_page_to_slint_image(path, page_num as u32) {
                    ui.set_export_preview_image(img);
                    ui.set_export_preview_page(page_num);
                }
            }
        });
    }

    {
        let ui_weak = ui.as_weak();
        let export_path = Rc::clone(&export_path);
        ui.on_handle_export_word(move || {
            let ui = ui_weak.unwrap();
            let current = export_path.borrow().clone();
            let Some(src) = current else { return };
            let stem = src.file_stem().unwrap_or_default().to_string_lossy();
            let default_name = format!("{}.docx", stem);
            let Some(dest) = save_file_dialog(&ui, &default_name) else { return };

            ui.set_is_processing(true);
            let ui_handle = ui.as_weak();
            std::thread::spawn(move || {
                let res = convert_pdf_to_docx(&src, &dest);
                let _ = slint::invoke_from_event_loop(move || {
                    if let Some(ui) = ui_handle.upgrade() {
                        ui.set_is_processing(false);
                        match res {
                            Ok(()) => {
                                ui.set_is_success(true);
                                let msg = format!("Konversi Word berhasil! Berkas disimpan di: {}", dest.display());
                                ui.set_status_msg(msg.clone().into());
                                trigger_success_feedback("PatchX PDF Studio", &msg);
                            }
                            Err(e) => {
                                ui.set_status_msg(format!("Gagal konversi ke Word: {}", e).into());
                            }
                        }
                    }
                });
            });
        });
    }

    {
        let ui_weak = ui.as_weak();
        let export_path_for_images = Rc::clone(&export_path);
        ui.on_handle_export_images(move || {
            let ui = ui_weak.unwrap();
            let current = export_path_for_images.borrow().clone();
            let Some(src) = current else { return };
            let Some(out_dir) = pick_folder_dialog(&ui) else { return };

            let format = ui.get_export_image_format().to_string().to_lowercase();
            let is_jpg = format == "jpg";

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
                                    let ext = if is_jpg { "jpg" } else { "png" };
                                    let out_img = out_dir.join(format!("Halaman_{:03}.{}", idx + 1, ext));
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
                        let msg = format!("Ekspor gambar berhasil! Disimpan di: {}", out_dir.display());
                        ui.set_status_msg(msg.clone().into());
                        trigger_success_feedback("PatchX PDF Studio", &msg);
                    }
                });
            });
        });

        let ui_weak2 = ui.as_weak();
        let export_path_fallback = Rc::clone(&export_path);
        ui.on_handle_export(move || {
            let ui = ui_weak2.unwrap();
            let current = export_path_fallback.borrow().clone();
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
                        let msg = format!("Ekspor gambar selesai! Disimpan di: {}", out_dir.display());
                        ui.set_status_msg(msg.clone().into());
                        trigger_success_feedback("PatchX PDF Studio", &msg);
                    }
                });
            });
        });
    }

    // === 3. ORGANIZE PDF ===
    {
        let ui_weak = ui.as_weak();
        let organize_path = Rc::clone(&organize_path);
        let organize_pages = Rc::clone(&organize_pages);
        ui.on_organize_pick_file(move || {
            let ui = ui_weak.unwrap();
            if let Some(path) = pick_file_dialog(&ui) {
                load_organize_file(&ui, path, &organize_path, &organize_pages);
            }
        });
    }

    {
        let ui_weak = ui.as_weak();
        let organize_path = Rc::clone(&organize_path);
        let organize_pages = Rc::clone(&organize_pages);
        ui.on_organize_change_page(move |page_num| {
            let ui = ui_weak.unwrap();
            if let Some(ref path) = *organize_path.borrow() {
                let pages = organize_pages.borrow();
                let is_mod = ui.get_organize_is_modified();
                update_organize_ui(&ui, path, &pages, page_num as usize, is_mod);
            }
        });
    }

    {
        let ui_weak = ui.as_weak();
        let organize_path = Rc::clone(&organize_path);
        let organize_pages = Rc::clone(&organize_pages);
        ui.on_organize_move_backward(move || {
            let ui = ui_weak.unwrap();
            if let Some(ref path) = *organize_path.borrow() {
                let mut pages = organize_pages.borrow_mut();
                let cur = (ui.get_organize_preview_page() as usize).saturating_sub(1);
                if cur > 0 && cur < pages.len() {
                    pages.swap(cur, cur - 1);
                    update_organize_ui(&ui, path, &pages, cur, true);
                    ui.set_status_msg(format!("Halaman dipindahkan mundur ke posisi {}.", cur).into());
                }
            }
        });
    }

    {
        let ui_weak = ui.as_weak();
        let organize_path = Rc::clone(&organize_path);
        let organize_pages = Rc::clone(&organize_pages);
        ui.on_organize_move_forward(move || {
            let ui = ui_weak.unwrap();
            if let Some(ref path) = *organize_path.borrow() {
                let mut pages = organize_pages.borrow_mut();
                let cur = (ui.get_organize_preview_page() as usize).saturating_sub(1);
                if cur + 1 < pages.len() {
                    pages.swap(cur, cur + 1);
                    update_organize_ui(&ui, path, &pages, cur + 2, true);
                    ui.set_status_msg(format!("Halaman dipindahkan maju ke posisi {}.", cur + 2).into());
                }
            }
        });
    }

    {
        let ui_weak = ui.as_weak();
        let organize_path = Rc::clone(&organize_path);
        let organize_pages = Rc::clone(&organize_pages);
        ui.on_organize_move_first(move || {
            let ui = ui_weak.unwrap();
            if let Some(ref path) = *organize_path.borrow() {
                let mut pages = organize_pages.borrow_mut();
                let cur = (ui.get_organize_preview_page() as usize).saturating_sub(1);
                if cur > 0 && cur < pages.len() {
                    let item = pages.remove(cur);
                    pages.insert(0, item);
                    update_organize_ui(&ui, path, &pages, 1, true);
                    ui.set_status_msg("Halaman dipindahkan menjadi halaman pertama (Cover).".into());
                }
            }
        });
    }

    {
        let ui_weak = ui.as_weak();
        let organize_path = Rc::clone(&organize_path);
        let organize_pages = Rc::clone(&organize_pages);
        ui.on_organize_move_last(move || {
            let ui = ui_weak.unwrap();
            if let Some(ref path) = *organize_path.borrow() {
                let mut pages = organize_pages.borrow_mut();
                let cur = (ui.get_organize_preview_page() as usize).saturating_sub(1);
                if cur + 1 < pages.len() {
                    let item = pages.remove(cur);
                    pages.push(item);
                    let last_pos = pages.len();
                    update_organize_ui(&ui, path, &pages, last_pos, true);
                    ui.set_status_msg("Halaman dipindahkan ke posisi paling akhir.".into());
                }
            }
        });
    }

    {
        let ui_weak = ui.as_weak();
        let organize_path = Rc::clone(&organize_path);
        let organize_pages = Rc::clone(&organize_pages);
        ui.on_organize_rotate_current(move |deg| {
            let ui = ui_weak.unwrap();
            if let Some(ref path) = *organize_path.borrow() {
                let mut pages = organize_pages.borrow_mut();
                let cur = (ui.get_organize_preview_page() as usize).saturating_sub(1);
                if cur < pages.len() {
                    pages[cur].1 = (pages[cur].1 + deg as i64).rem_euclid(360);
                    update_organize_ui(&ui, path, &pages, cur + 1, true);
                    ui.set_status_msg(format!("Rotasi lembar halaman {} diubah (+{}°).", cur + 1, deg).into());
                }
            }
        });
    }

    {
        let ui_weak = ui.as_weak();
        let organize_path = Rc::clone(&organize_path);
        let organize_pages = Rc::clone(&organize_pages);
        ui.on_organize_delete_current(move || {
            let ui = ui_weak.unwrap();
            if let Some(ref path) = *organize_path.borrow() {
                let mut pages = organize_pages.borrow_mut();
                let cur = (ui.get_organize_preview_page() as usize).saturating_sub(1);
                if pages.len() > 1 && cur < pages.len() {
                    pages.remove(cur);
                    let new_pos = if cur >= pages.len() { pages.len() } else { cur + 1 };
                    update_organize_ui(&ui, path, &pages, new_pos, true);
                    ui.set_status_msg(format!("Halaman dihapus. Sisa {} halaman aktif.", pages.len()).into());
                }
            }
        });
    }

    {
        let ui_weak = ui.as_weak();
        let organize_path = Rc::clone(&organize_path);
        let organize_pages = Rc::clone(&organize_pages);
        ui.on_organize_rotate_all(move |deg| {
            let ui = ui_weak.unwrap();
            if let Some(ref path) = *organize_path.borrow() {
                let mut pages = organize_pages.borrow_mut();
                let cur = (ui.get_organize_preview_page() as usize).saturating_sub(1);
                for item in pages.iter_mut() {
                    item.1 = (item.1 + deg as i64).rem_euclid(360);
                }
                update_organize_ui(&ui, path, &pages, cur + 1, true);
                ui.set_status_msg(format!("Seluruh halaman diputar serentak +{}°.", deg).into());
            }
        });
    }

    {
        let ui_weak = ui.as_weak();
        let organize_path = Rc::clone(&organize_path);
        let organize_pages = Rc::clone(&organize_pages);
        ui.on_organize_reverse_all(move || {
            let ui = ui_weak.unwrap();
            if let Some(ref path) = *organize_path.borrow() {
                let mut pages = organize_pages.borrow_mut();
                pages.reverse();
                update_organize_ui(&ui, path, &pages, 1, true);
                ui.set_status_msg("Urutan seluruh halaman dibalik (Reverse Order).".into());
            }
        });
    }

    {
        let ui_weak = ui.as_weak();
        let organize_path = Rc::clone(&organize_path);
        let organize_pages = Rc::clone(&organize_pages);
        ui.on_organize_reset(move || {
            let ui = ui_weak.unwrap();
            if let Some(ref path) = *organize_path.borrow() {
                let total = get_pdf_page_count(path).unwrap_or(0);
                let mut pages = organize_pages.borrow_mut();
                *pages = (1..=(total as u32)).map(|p| (p, 0)).collect();
                update_organize_ui(&ui, path, &pages, 1, false);
                ui.set_status_msg("Urutan dan rotasi dokumen di-reset ke berkas asli.".into());
            }
        });
    }

    {
        let ui_weak = ui.as_weak();
        let organize_path = Rc::clone(&organize_path);
        let organize_pages = Rc::clone(&organize_pages);
        ui.on_handle_organize(move || {
            let ui = ui_weak.unwrap();
            let current = organize_path.borrow().clone();
            let Some(src) = current else { return };
            let pages = organize_pages.borrow().clone();
            if pages.is_empty() { return; }

            let stem = src.file_stem().unwrap_or_default().to_string_lossy();
            let default_name = format!("{}_Terorganisir.pdf", stem);
            let Some(dest) = save_file_dialog(&ui, &default_name) else { return };

            ui.set_is_processing(true);
            let ui_handle = ui.as_weak();
            std::thread::spawn(move || {
                let res = reorder_and_save_pdf(&src, &dest, &pages);
                let _ = slint::invoke_from_event_loop(move || {
                    if let Some(ui) = ui_handle.upgrade() {
                        ui.set_is_processing(false);
                        match res {
                            Ok(()) => {
                                ui.set_is_success(true);
                                let msg = format!("Dokumen terorganisir berhasil disimpan di: {}", dest.display());
                                ui.set_status_msg(msg.clone().into());
                                trigger_success_feedback("PatchX PDF Studio", &msg);
                            }
                            Err(e) => {
                                ui.set_status_msg(format!("Gagal menyimpan dokumen: {}", e).into());
                            }
                        }
                    }
                });
            });
        });
    }

    // === 4. KOMPRES PDF ===
    {
        let ui_weak = ui.as_weak();
        let compress_path = Rc::clone(&compress_path);
        ui.on_compress_pick_file(move || {
            let ui = ui_weak.unwrap();
            if let Some(path) = pick_file_dialog(&ui) {
                load_compress_file(&ui, path, &compress_path);
            }
        });
    }

    {
        let ui_weak = ui.as_weak();
        let compress_path = Rc::clone(&compress_path);
        ui.on_compress_change_page(move |page_num| {
            let ui = ui_weak.unwrap();
            if let Some(ref path) = *compress_path.borrow() {
                if let Some(img) = render_pdf_page_to_slint_image(path, page_num as u32) {
                    ui.set_compress_preview_image(img);
                    ui.set_compress_preview_page(page_num);
                }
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
                                trigger_success_feedback("PatchX PDF Studio", "Kompresi PDF berhasil!");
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
