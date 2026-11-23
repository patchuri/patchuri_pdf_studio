#![windows_subsystem = "windows"]

mod engine;
mod handlers;
mod utils;

use i_slint_backend_winit::{
    winit::event::WindowEvent,
    EventResult, WinitWindowAccessor,
};
use std::cell::RefCell;
use std::path::PathBuf;
use std::rc::Rc;
use utils::{
    apply_native_window_icon, collect_convert_files_recursive, collect_pdf_files_recursive,
    is_convert_supported, refresh_editor_view, sync_convert_file_list_to_ui, sync_file_list_to_ui,
};

slint::include_modules!();

fn main() -> Result<(), slint::PlatformError> {
    let ui = AppWindow::new()?;
    ui.window()
        .set_size(slint::LogicalSize::new(1200.0, 780.0));

    let ui_icon_weak = ui.as_weak();
    let _ = slint::invoke_from_event_loop(move || {
        if let Some(ui) = ui_icon_weak.upgrade() {
            apply_native_window_icon(&ui);
        }
    });

    // Shared State per Fitur
    let merge_files = Rc::new(RefCell::new(Vec::<PathBuf>::new()));
    let convert_files = Rc::new(RefCell::new(Vec::<PathBuf>::new()));
    let edit_path = Rc::new(RefCell::new(None::<PathBuf>));
    let split_path = Rc::new(RefCell::new(None::<PathBuf>));
    let export_path = Rc::new(RefCell::new(None::<PathBuf>));
    let organize_path = Rc::new(RefCell::new(None::<PathBuf>));
    let organize_pages = Rc::new(RefCell::new(Vec::<(u32, i64)>::new()));
    let compress_path = Rc::new(RefCell::new(None::<PathBuf>));

    // === LISTENER DRAG & DROP FILE / FOLDER DARI WINDOWS EXPLORER ===
    {
        let ui_weak = ui.as_weak();
        let merge_files = Rc::clone(&merge_files);
        let convert_files = Rc::clone(&convert_files);
        let edit_path = Rc::clone(&edit_path);
        let split_path = Rc::clone(&split_path);
        let export_path = Rc::clone(&export_path);
        let organize_path = Rc::clone(&organize_path);
        let organize_pages = Rc::clone(&organize_pages);
        let compress_path = Rc::clone(&compress_path);
        ui.window().on_winit_window_event(move |_window, event| {
            let Some(ui) = ui_weak.upgrade() else {
                return EventResult::Propagate;
            };

            let active_tab = ui.get_active_tab();

            match event {
                WindowEvent::HoveredFile(_) => {
                    if active_tab == "convert" {
                        ui.set_convert_is_dragging(true);
                    } else if active_tab == "gabung" {
                        ui.set_is_dragging(true);
                    } else if active_tab == "splitter" {
                        ui.set_split_is_dragging(true);
                    } else if active_tab == "pdf_to_office" {
                        ui.set_export_is_dragging(true);
                    } else if active_tab == "kompresor" {
                        ui.set_compress_is_dragging(true);
                    } else if active_tab == "organize" {
                        ui.set_organize_is_dragging(true);
                    }
                    EventResult::Propagate
                }
                WindowEvent::HoveredFileCancelled => {
                    ui.set_convert_is_dragging(false);
                    ui.set_is_dragging(false);
                    ui.set_split_is_dragging(false);
                    ui.set_export_is_dragging(false);
                    ui.set_compress_is_dragging(false);
                    ui.set_organize_is_dragging(false);
                    EventResult::Propagate
                }
                WindowEvent::DroppedFile(path) => {
                    ui.set_convert_is_dragging(false);
                    ui.set_is_dragging(false);
                    ui.set_split_is_dragging(false);
                    ui.set_export_is_dragging(false);
                    ui.set_compress_is_dragging(false);
                    ui.set_organize_is_dragging(false);

                    if active_tab == "convert" {
                        let mut list = convert_files.borrow_mut();
                        let mut added = 0;
                        if path.is_file() {
                            if is_convert_supported(&path) && !list.contains(&path) {
                                list.push(path.clone());
                                added += 1;
                            }
                        } else if path.is_dir() {
                            let mut dir_files = Vec::new();
                            collect_convert_files_recursive(&path, &mut dir_files);
                            dir_files.sort();
                            for p in dir_files {
                                if !list.contains(&p) {
                                    list.push(p);
                                    added += 1;
                                }
                            }
                        }
                        if added > 0 {
                            sync_convert_file_list_to_ui(&ui, &list);
                            ui.set_is_success(false);
                            ui.set_status_msg(
                                format!(
                                    "{} file ditambahkan via Drag & Drop (Total: {} siap dikonversi).",
                                    added,
                                    list.len()
                                )
                                .into(),
                            );
                        }
                    } else if active_tab == "read_edit" {
                        if path.is_file()
                            && path
                                .extension()
                                .map(|e| e.eq_ignore_ascii_case("pdf"))
                                .unwrap_or(false)
                        {
                            ui.set_is_processing(true);
                            refresh_editor_view(&ui, &path, 1);
                            *edit_path.borrow_mut() = Some(path.clone());
                            ui.set_has_edit_file(true);
                            ui.set_zoom_percent(100);
                            ui.set_is_success(false);
                            ui.set_is_processing(false);
                            ui.set_status_msg(
                                format!("Dokumen PDF dimuat via Drag & Drop ({} halaman).", ui.get_total_pages()).into(),
                            );
                        }
                    } else if active_tab == "splitter" {
                        if path.is_file()
                            && path
                                .extension()
                                .map(|e| e.eq_ignore_ascii_case("pdf"))
                                .unwrap_or(false)
                        {
                            handlers::tools::load_split_file(&ui, path.clone(), &split_path);
                        }
                    } else if active_tab == "pdf_to_office" {
                        if path.is_file()
                            && path
                                .extension()
                                .map(|e| e.eq_ignore_ascii_case("pdf"))
                                .unwrap_or(false)
                        {
                            handlers::tools::load_export_file(&ui, path.clone(), &export_path);
                        }
                    } else if active_tab == "kompresor" {
                        if path.is_file()
                            && path
                                .extension()
                                .map(|e| e.eq_ignore_ascii_case("pdf"))
                                .unwrap_or(false)
                        {
                            handlers::tools::load_compress_file(&ui, path.clone(), &compress_path);
                        }
                    } else if active_tab == "organize" {
                        if path.is_file()
                            && path
                                .extension()
                                .map(|e| e.eq_ignore_ascii_case("pdf"))
                                .unwrap_or(false)
                        {
                            handlers::tools::load_organize_file(&ui, path.clone(), &organize_path, &organize_pages);
                        }
                    } else {
                        // Jika file non-PDF didrop saat bukan di tab convert, otomatis arahkan ke konversi
                        let is_pdf = path.is_file()
                            && path
                                .extension()
                                .map(|e| e.eq_ignore_ascii_case("pdf"))
                                .unwrap_or(false);

                        if path.is_file() && is_convert_supported(&path) && !is_pdf {
                            ui.set_active_tab("convert".into());
                            let mut list = convert_files.borrow_mut();
                            if !list.contains(&path) {
                                list.push(path.clone());
                                sync_convert_file_list_to_ui(&ui, &list);
                                ui.set_is_success(false);
                                ui.set_status_msg(
                                    format!("File dialihkan ke Tab Konversi (Total: {}).", list.len()).into(),
                                );
                            }
                        } else {
                            let mut list = merge_files.borrow_mut();
                            let mut added_count = 0;

                            if path.is_file() {
                                if is_pdf && !list.contains(&path) {
                                    list.push(path.clone());
                                    added_count += 1;
                                }
                            } else if path.is_dir() {
                                let mut dir_pdfs = Vec::new();
                                collect_pdf_files_recursive(&path, &mut dir_pdfs);
                                dir_pdfs.sort();
                                for pdf in dir_pdfs {
                                    if !list.contains(&pdf) {
                                        list.push(pdf);
                                        added_count += 1;
                                    }
                                }
                            }

                            if added_count > 0 {
                                ui.set_active_tab("gabung".into());
                                sync_file_list_to_ui(&ui, &list);
                                ui.set_is_success(false);
                                ui.set_status_msg(
                                    format!(
                                        "{} file PDF ditambahkan via Drag & Drop (Total: {}).",
                                        added_count,
                                        list.len()
                                    )
                                    .into(),
                                );
                            }
                        }
                    }
                    EventResult::Propagate
                }
                _ => EventResult::Propagate,
            }
        });
    }

    // === REGISTRASI MODULAR HANDLERS ===
    handlers::read_edit::setup(&ui, Rc::clone(&edit_path));
    handlers::merger::setup(&ui, Rc::clone(&merge_files));
    handlers::converter::setup(&ui, Rc::clone(&convert_files));
    handlers::tools::setup(
        &ui,
        Rc::clone(&split_path),
        Rc::clone(&export_path),
        Rc::clone(&organize_path),
        Rc::clone(&organize_pages),
        Rc::clone(&compress_path),
    );
    handlers::settings::setup(&ui);

    ui.run()
}
