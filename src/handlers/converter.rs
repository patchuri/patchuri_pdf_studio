use crate::engine::convert_and_process_files;
use crate::utils::{
    is_convert_supported, pick_convert_files_dialog, pick_folder_dialog,
    sync_convert_file_list_to_ui, trigger_success_feedback,
};
use crate::AppWindow;
use slint::ComponentHandle;
use std::cell::RefCell;
use std::fs;
use std::path::PathBuf;
use std::rc::Rc;

pub fn setup(ui: &AppWindow, convert_files: Rc<RefCell<Vec<PathBuf>>>) {
    // 1. Convert Add Files
    {
        let ui_weak = ui.as_weak();
        let convert_files = Rc::clone(&convert_files);
        ui.on_convert_add_files(move || {
            let ui = ui_weak.unwrap();
            if let Some(paths) = pick_convert_files_dialog(&ui) {
                let mut list = convert_files.borrow_mut();
                for p in paths {
                    if is_convert_supported(&p) && !list.contains(&p) {
                        list.push(p);
                    }
                }
                sync_convert_file_list_to_ui(&ui, &list);
                ui.set_is_success(false);
                ui.set_status_msg(format!("Total: {} file siap dikonversi.", list.len()).into());
            }
        });
    }

    // 2. Convert Add Folder
    {
        let ui_weak = ui.as_weak();
        let convert_files = Rc::clone(&convert_files);
        ui.on_convert_add_folder(move || {
            let ui = ui_weak.unwrap();
            if let Some(dir) = pick_folder_dialog(&ui) {
                let mut found = Vec::new();
                if let Ok(entries) = fs::read_dir(&dir) {
                    for entry in entries.flatten() {
                        let p = entry.path();
                        if p.is_file() && is_convert_supported(&p) {
                            found.push(p);
                        }
                    }
                }
                found.sort();

                let mut list = convert_files.borrow_mut();
                for p in found {
                    if !list.contains(&p) {
                        list.push(p);
                    }
                }
                sync_convert_file_list_to_ui(&ui, &list);
                ui.set_is_success(false);
                ui.set_status_msg(format!("Total: {} file siap dikonversi.", list.len()).into());
            }
        });
    }

    // 3. Convert Move Up
    {
        let ui_weak = ui.as_weak();
        let convert_files = Rc::clone(&convert_files);
        ui.on_convert_move_up(move || {
            let ui = ui_weak.unwrap();
            let idx = ui.get_convert_selected_idx();
            if idx > 0 {
                let mut list = convert_files.borrow_mut();
                list.swap(idx as usize, (idx - 1) as usize);
                sync_convert_file_list_to_ui(&ui, &list);
                ui.set_convert_selected_idx(idx - 1);
            }
        });
    }

    // 4. Convert Move Down
    {
        let ui_weak = ui.as_weak();
        let convert_files = Rc::clone(&convert_files);
        ui.on_convert_move_down(move || {
            let ui = ui_weak.unwrap();
            let idx = ui.get_convert_selected_idx();
            let mut list = convert_files.borrow_mut();
            if idx >= 0 && ((idx + 1) as usize) < list.len() {
                list.swap(idx as usize, (idx + 1) as usize);
                sync_convert_file_list_to_ui(&ui, &list);
                ui.set_convert_selected_idx(idx + 1);
            }
        });
    }

    // 5. Convert Remove Selected
    {
        let ui_weak = ui.as_weak();
        let convert_files = Rc::clone(&convert_files);
        ui.on_convert_remove_selected(move || {
            let ui = ui_weak.unwrap();
            let idx = ui.get_convert_selected_idx();
            let mut list = convert_files.borrow_mut();
            if idx >= 0 && (idx as usize) < list.len() {
                list.remove(idx as usize);
                sync_convert_file_list_to_ui(&ui, &list);
                if list.is_empty() {
                    ui.set_convert_selected_idx(-1);
                } else if (idx as usize) >= list.len() {
                    ui.set_convert_selected_idx((list.len() - 1) as i32);
                } else {
                    ui.set_convert_selected_idx(idx);
                }
                ui.set_status_msg(format!("Item dihapus. Sisa: {} file.", list.len()).into());
            }
        });
    }

    // 6. Convert Clear Files
    {
        let ui_weak = ui.as_weak();
        let convert_files = Rc::clone(&convert_files);
        ui.on_convert_clear_files(move || {
            let ui = ui_weak.unwrap();
            convert_files.borrow_mut().clear();
            sync_convert_file_list_to_ui(&ui, &[]);
            ui.set_convert_selected_idx(-1);
            ui.set_is_success(false);
            ui.set_status_msg("Daftar antrean konversi dibersihkan.".into());
        });
    }

    // 7. Handle Convert
    {
        let ui_weak = ui.as_weak();
        let convert_files = Rc::clone(&convert_files);
        ui.on_handle_convert(move || {
            let ui = ui_weak.unwrap();
            let list = convert_files.borrow().clone();
            if list.is_empty() {
                return;
            }

            let merge_all = ui.get_convert_merge_all();
            let auto_compress = ui.get_convert_auto_compress();
            let prefix = ui.get_convert_prefix_name().to_string();

            let target_out_dir = if let Some(dir) = pick_folder_dialog(&ui) {
                dir
            } else {
                return;
            };

            ui.set_is_processing(true);
            ui.set_status_msg("Memproses konversi ke PDF...".into());

            let ui_handle = ui.as_weak();
            std::thread::spawn(move || {
                let res = convert_and_process_files(
                    &list,
                    &target_out_dir,
                    merge_all,
                    auto_compress,
                    &prefix,
                );

                let _ = slint::invoke_from_event_loop(move || {
                    if let Some(ui) = ui_handle.upgrade() {
                        ui.set_is_processing(false);
                        match res {
                            Ok(out_path) => {
                                ui.set_is_success(true);
                                let msg = format!("Konversi berhasil! Disimpan ke: {}", out_path.display());
                                ui.set_status_msg(msg.clone().into());
                                trigger_success_feedback("PatchX PDF Studio", &msg);
                            }
                            Err(e) => {
                                ui.set_is_success(false);
                                ui.set_status_msg(format!("Gagal konversi: {}", e).into());
                            }
                        }
                    }
                });
            });
        });
    }
}
