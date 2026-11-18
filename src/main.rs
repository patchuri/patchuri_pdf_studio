#![windows_subsystem = "windows"]

mod engine;
mod handlers;
mod utils;

use i_slint_backend_winit::{
    winit::event::WindowEvent,
    EventResult, WinitWindowAccessor,
};
use std::cell::RefCell;
use std::fs;
use std::path::PathBuf;
use std::rc::Rc;
use utils::{
    apply_native_window_icon, is_convert_supported, sync_convert_file_list_to_ui,
    sync_file_list_to_ui,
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
    let compress_path = Rc::new(RefCell::new(None::<PathBuf>));

    // === LISTENER DRAG & DROP FILE / FOLDER DARI WINDOWS EXPLORER ===
    {
        let ui_weak = ui.as_weak();
        let merge_files = Rc::clone(&merge_files);
        let convert_files = Rc::clone(&convert_files);
        ui.window().on_winit_window_event(move |_window, event| {
            let Some(ui) = ui_weak.upgrade() else {
                return EventResult::Propagate;
            };

            let is_convert_tab = ui.get_active_tab() == "convert";

            match event {
                WindowEvent::HoveredFile(_) => {
                    if is_convert_tab {
                        ui.set_convert_is_dragging(true);
                    } else {
                        ui.set_is_dragging(true);
                    }
                    EventResult::Propagate
                }
                WindowEvent::HoveredFileCancelled => {
                    ui.set_convert_is_dragging(false);
                    ui.set_is_dragging(false);
                    EventResult::Propagate
                }
                WindowEvent::DroppedFile(path) => {
                    ui.set_convert_is_dragging(false);
                    ui.set_is_dragging(false);

                    if is_convert_tab {
                        let mut list = convert_files.borrow_mut();
                        let mut added = 0;
                        if path.is_file() && is_convert_supported(&path) && !list.contains(&path) {
                            list.push(path.clone());
                            added += 1;
                        } else if path.is_dir() {
                            if let Ok(entries) = fs::read_dir(&path) {
                                for entry in entries.flatten() {
                                    let p = entry.path();
                                    if p.is_file() && is_convert_supported(&p) && !list.contains(&p) {
                                        list.push(p);
                                        added += 1;
                                    }
                                }
                            }
                        }
                        if added > 0 {
                            sync_convert_file_list_to_ui(&ui, &list);
                            ui.set_status_msg(format!("{} file ditambahkan ke antrean konversi.", added).into());
                        }
                    } else {
                        let mut list = merge_files.borrow_mut();
                        let mut added_count = 0;

                        if path.is_file() {
                            if path
                                .extension()
                                .map(|e| e.eq_ignore_ascii_case("pdf"))
                                .unwrap_or(false)
                                && !list.contains(&path)
                            {
                                list.push(path.clone());
                                added_count += 1;
                            }
                        } else if path.is_dir() {
                            if let Ok(entries) = fs::read_dir(&path) {
                                let mut dir_pdfs: Vec<PathBuf> = entries
                                    .flatten()
                                    .map(|e| e.path())
                                    .filter(|sub| {
                                        sub.is_file()
                                            && sub
                                                .extension()
                                                .map(|ext| ext.eq_ignore_ascii_case("pdf"))
                                                .unwrap_or(false)
                                    })
                                    .collect();
                                dir_pdfs.sort();
                                for pdf in dir_pdfs {
                                    if !list.contains(&pdf) {
                                        list.push(pdf);
                                        added_count += 1;
                                    }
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
        Rc::clone(&compress_path),
    );

    ui.run()
}
