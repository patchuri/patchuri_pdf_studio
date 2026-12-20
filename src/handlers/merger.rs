use crate::engine::merge_pdf_files;
use crate::utils::{
    pick_files_dialog, pick_folder_dialog, save_file_dialog, sync_file_list_to_ui,
    trigger_success_feedback,
};
use crate::AppWindow;
use slint::ComponentHandle;
use std::cell::RefCell;
use std::fs;
use std::path::PathBuf;
use std::rc::Rc;

pub fn setup(ui: &AppWindow, merge_files: Rc<RefCell<Vec<PathBuf>>>) {
    // 1. Add Files
    {
        let ui_weak = ui.as_weak();
        let merge_files = Rc::clone(&merge_files);
        ui.on_add_files(move || {
            let ui = ui_weak.unwrap();
            if let Some(paths) = pick_files_dialog(&ui) {
                let mut list = merge_files.borrow_mut();
                for p in paths {
                    if !list.contains(&p) {
                        list.push(p);
                    }
                }
                sync_file_list_to_ui(&ui, &list);
                ui.set_is_success(false);
                ui.set_status_msg(format!("Total: {} file dipilih.", list.len()).into());
            }
        });
    }

    // 2. Add Folder
    {
        let ui_weak = ui.as_weak();
        let merge_files = Rc::clone(&merge_files);
        ui.on_add_folder(move || {
            let ui = ui_weak.unwrap();
            if let Some(dir) = pick_folder_dialog(&ui) {
                let mut found = Vec::new();
                if let Ok(entries) = fs::read_dir(&dir) {
                    for entry in entries.flatten() {
                        let p = entry.path();
                        if p.is_file()
                            && p.extension()
                                .map(|e| e.eq_ignore_ascii_case("pdf"))
                                .unwrap_or(false)
                        {
                            found.push(p);
                        }
                    }
                }
                found.sort();

                let mut list = merge_files.borrow_mut();
                for p in found {
                    if !list.contains(&p) {
                        list.push(p);
                    }
                }
                sync_file_list_to_ui(&ui, &list);
                ui.set_is_success(false);
                ui.set_status_msg(format!("Total: {} file dipilih.", list.len()).into());
            }
        });
    }

    // 3. Move Up
    {
        let ui_weak = ui.as_weak();
        let merge_files = Rc::clone(&merge_files);
        ui.on_move_up(move || {
            let ui = ui_weak.unwrap();
            let idx = ui.get_selected_idx();
            if idx > 0 {
                let mut list = merge_files.borrow_mut();
                list.swap(idx as usize, (idx - 1) as usize);
                sync_file_list_to_ui(&ui, &list);
                ui.set_selected_idx(idx - 1);
            }
        });
    }

    // 4. Move Down
    {
        let ui_weak = ui.as_weak();
        let merge_files = Rc::clone(&merge_files);
        ui.on_move_down(move || {
            let ui = ui_weak.unwrap();
            let idx = ui.get_selected_idx();
            let mut list = merge_files.borrow_mut();
            if idx >= 0 && ((idx + 1) as usize) < list.len() {
                list.swap(idx as usize, (idx + 1) as usize);
                sync_file_list_to_ui(&ui, &list);
                ui.set_selected_idx(idx + 1);
            }
        });
    }

    // 5. Remove Selected
    {
        let ui_weak = ui.as_weak();
        let merge_files = Rc::clone(&merge_files);
        ui.on_remove_selected(move || {
            let ui = ui_weak.unwrap();
            let idx = ui.get_selected_idx();
            let mut list = merge_files.borrow_mut();
            if idx >= 0 && (idx as usize) < list.len() {
                list.remove(idx as usize);
                sync_file_list_to_ui(&ui, &list);
                if list.is_empty() {
                    ui.set_selected_idx(-1);
                } else if (idx as usize) >= list.len() {
                    ui.set_selected_idx((list.len() - 1) as i32);
                } else {
                    ui.set_selected_idx(idx);
                }
                ui.set_status_msg(format!("Item dihapus. Sisa: {} file.", list.len()).into());
            }
        });
    }

    // 6. Clear Files
    {
        let ui_weak = ui.as_weak();
        let merge_files = Rc::clone(&merge_files);
        ui.on_clear_files(move || {
            let ui = ui_weak.unwrap();
            merge_files.borrow_mut().clear();
            sync_file_list_to_ui(&ui, &[]);
            ui.set_selected_idx(-1);
            ui.set_is_success(false);
            ui.set_status_msg("Daftar antrean dibersihkan.".into());
        });
    }

    // 7. Handle Merge
    {
        let ui_weak = ui.as_weak();
        let merge_files = Rc::clone(&merge_files);
        ui.on_handle_merge(move || {
            let ui = ui_weak.unwrap();
            let list = merge_files.borrow().clone();
            if list.is_empty() {
                return;
            }

            let compress_flag = ui.get_auto_compress();
            if let Some(output_path) = save_file_dialog(&ui, "Hasil_Gabungan.pdf") {
                let total_in: u64 = list
                    .iter()
                    .filter_map(|p| fs::metadata(p).ok().map(|m| m.len()))
                    .sum();

                ui.set_is_processing(true);
                match merge_pdf_files(&list, output_path.clone(), compress_flag) {
                    Ok(_) => {
                        let out_bytes = fs::metadata(&output_path).map(|m| m.len()).unwrap_or(0);
                        let in_mb = total_in as f64 / (1024.0 * 1024.0);
                        let out_mb = out_bytes as f64 / (1024.0 * 1024.0);

                        let msg = if compress_flag {
                            format!("Selesai & terkompresi! ({:.2} MB -> {:.2} MB)", in_mb, out_mb)
                        } else {
                            format!("Penggabungan berhasil disimpan! (Ukuran: {:.2} MB)", out_mb)
                        };

                        ui.set_is_success(true);
                        ui.set_status_msg(msg.clone().into());
                        trigger_success_feedback("PatchX PDF Studio", &msg);
                    }
                    Err(e) => {
                        ui.set_is_success(false);
                        ui.set_status_msg(format!("Gagal menggabungkan PDF: {}", e).into());
                    }
                }
                ui.set_is_processing(false);
            }
        });
    }
}
