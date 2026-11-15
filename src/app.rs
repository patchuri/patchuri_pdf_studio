use dioxus::prelude::*;
use std::fs;
use std::io::{Read, Write};
use std::net::TcpListener;
use std::path::PathBuf;
use std::sync::{Arc, Mutex, OnceLock};

use crate::engine::{
    add_text_watermark, delete_pdf_page, get_pdf_page_count, merge_pdf_files, rotate_pdf_page,
};

const CSS_STYLE: &str = include_str!("../assets/style.css");

// Server HTTP lokal ringan agar WebView2 dapat merender PDF ukuran besar tanpa blank
static PREVIEW_SERVER: OnceLock<(u16, Arc<Mutex<Option<PathBuf>>>)> = OnceLock::new();

fn start_or_update_preview_server(pdf_path: PathBuf) -> String {
    let (port, shared_path) = PREVIEW_SERVER.get_or_init(|| {
        let listener = TcpListener::bind("127.0.0.1:0").expect("Gagal bind port preview");
        let port = listener.local_addr().unwrap().port();
        let path_slot = Arc::new(Mutex::new(None::<PathBuf>));
        let path_clone = Arc::clone(&path_slot);

        std::thread::spawn(move || {
            for stream in listener.incoming().flatten() {
                let mut stream = stream;
                let mut buf = [0u8; 1024];
                let _ = stream.read(&mut buf);

                let file_bytes = {
                    let guard = path_clone.lock().unwrap();
                    guard.as_ref().and_then(|p| fs::read(p).ok())
                };

                if let Some(bytes) = file_bytes {
                    let header = format!(
                        "HTTP/1.1 200 OK\r\nContent-Type: application/pdf\r\nContent-Length: {}\r\nCache-Control: no-store\r\n\r\n",
                        bytes.len()
                    );
                    let _ = stream.write_all(header.as_bytes());
                    let _ = stream.write_all(&bytes);
                } else {
                    let _ = stream.write_all(b"HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\n\r\n");
                }
            }
        });

        (port, path_slot)
    });

    *shared_path.lock().unwrap() = Some(pdf_path);
    let ts = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis();
    format!("http://127.0.0.1:{}/preview.pdf?t={}", port, ts)
}

fn trigger_success_feedback(title: &str, body: &str) {
    let title_owned = title.to_string();
    let body_owned = body.to_string();

    std::thread::spawn(move || {
        // 1. Bunyikan suara notifikasi bawaan Windows tanpa membuka jendela CMD
        #[cfg(target_os = "windows")]
        {
            use std::os::windows::process::CommandExt;
            const CREATE_NO_WINDOW: u32 = 0x08000000;
            let _ = std::process::Command::new("rundll32.exe")
                .args(["user32.dll,MessageBeep", "0x00000040"]) // MB_ICONASTERISK
                .creation_flags(CREATE_NO_WINDOW)
                .spawn();
        }

        // 2. Tampilkan Desktop Toast Notification Windows
        let _ = notify_rust::Notification::new()
            .summary(&title_owned)
            .body(&body_owned)
            .appname("Patchuri PDF Studio")
            .show();
    });
}

#[component]
pub fn App() -> Element {
    // State untuk tab Read & Edit
    let mut edit_file_path = use_signal(|| None::<PathBuf>);
    let mut edit_preview_url = use_signal(|| None::<String>);
    let mut edit_total_pages = use_signal(|| 0usize);
    let mut edit_target_page = use_signal(|| 1u32);
    let mut watermark_text = use_signal(|| "DOKUMEN RAHASIA".to_string());
    let mut watermark_x = use_signal(|| 50.0f32);
    let mut watermark_y = use_signal(|| 50.0f32);

    // State untuk tab Gabung PDF
    let mut files = use_signal(|| Vec::<PathBuf>::new());
    let mut selected_idx = use_signal(|| None::<usize>);
    let mut auto_compress = use_signal(|| false);
    let mut status_msg = use_signal(|| "Siap digunakan.".to_string());
    let mut is_success = use_signal(|| false);
    let mut is_processing = use_signal(|| false);
    let mut active_tab = use_signal(|| "read_edit".to_string());

    let open_edit_pdf = move |_| {
        spawn(async move {
            let picked = tokio::task::spawn_blocking(|| {
                rfd::FileDialog::new()
                    .add_filter("PDF Files", &["pdf"])
                    .pick_file()
            })
            .await
            .unwrap_or(None);

            if let Some(path) = picked {
                let path_clone = path.clone();
                let info = tokio::task::spawn_blocking(move || {
                    let count = get_pdf_page_count(&path_clone).unwrap_or(0);
                    let url = Some(start_or_update_preview_server(path_clone));
                    (count, url)
                })
                .await
                .unwrap_or((0, None));

                edit_file_path.set(Some(path));
                edit_total_pages.set(info.0);
                edit_target_page.set(1);
                edit_preview_url.set(info.1);
                status_msg.set(format!("Dokumen dimuat ({} halaman).", info.0));
            }
        });
    };

    let mut apply_rotate = move |angle: i64| {
        let Some(current_path) = edit_file_path() else {
            return;
        };
        let target = edit_target_page();
        is_processing.set(true);
        status_msg.set("Memutar halaman PDF...".to_string());

        spawn(async move {
            let temp_out = std::env::temp_dir().join("patchuri_edit_preview.pdf");
            let temp_clone = temp_out.clone();
            let res = tokio::task::spawn_blocking(move || {
                rotate_pdf_page(&current_path, &temp_clone, target, angle)?;
                let url = Some(start_or_update_preview_server(temp_clone));
                Ok::<Option<String>, Box<dyn std::error::Error + Send + Sync>>(url)
            })
            .await;

            is_processing.set(false);
            if let Ok(Ok(url)) = res {
                edit_file_path.set(Some(temp_out));
                edit_preview_url.set(url);
                status_msg.set("Rotasi halaman berhasil diterapkan pada preview.".to_string());
            } else {
                status_msg.set("Gagal memutar halaman PDF.".to_string());
            }
        });
    };

    let apply_delete_page = move |_| {
        let Some(current_path) = edit_file_path() else {
            return;
        };
        let target = edit_target_page();
        is_processing.set(true);
        status_msg.set("Menghapus halaman PDF...".to_string());

        spawn(async move {
            let temp_out = std::env::temp_dir().join("patchuri_edit_preview.pdf");
            let temp_clone = temp_out.clone();
            let res = tokio::task::spawn_blocking(move || {
                delete_pdf_page(&current_path, &temp_clone, target)?;
                let count = get_pdf_page_count(&temp_clone).unwrap_or(0);
                let url = Some(start_or_update_preview_server(temp_clone));
                Ok::<(usize, Option<String>), Box<dyn std::error::Error + Send + Sync>>((
                    count, url,
                ))
            })
            .await;

            is_processing.set(false);
            match res {
                Ok(Ok((new_count, url))) => {
                    edit_file_path.set(Some(temp_out));
                    edit_total_pages.set(new_count);
                    if target as usize > new_count {
                        edit_target_page.set(new_count as u32);
                    }
                    edit_preview_url.set(url);
                    status_msg.set(format!(
                        "Halaman {} dihapus. Sisa {} halaman.",
                        target, new_count
                    ));
                }
                Ok(Err(e)) => status_msg.set(format!("Gagal: {}", e)),
                Err(_) => status_msg.set("Error sistem saat menghapus halaman.".to_string()),
            }
        });
    };

    let apply_watermark = move |_| {
        let Some(current_path) = edit_file_path() else {
            return;
        };
        let text = watermark_text();
        let px = watermark_x();
        let py = watermark_y();
        if text.trim().is_empty() {
            status_msg.set("Teks watermark tidak boleh kosong.".to_string());
            return;
        }

        is_processing.set(true);
        status_msg.set("Menambahkan teks/stempel ke PDF...".to_string());

        spawn(async move {
            let temp_out = std::env::temp_dir().join("patchuri_edit_preview.pdf");
            let temp_clone = temp_out.clone();
            let res = tokio::task::spawn_blocking(move || {
                add_text_watermark(&current_path, &temp_clone, &text, px, py, 18.0)?;
                let url = Some(start_or_update_preview_server(temp_clone));
                Ok::<Option<String>, Box<dyn std::error::Error + Send + Sync>>(url)
            })
            .await;

            is_processing.set(false);
            if let Ok(Ok(url)) = res {
                edit_file_path.set(Some(temp_out));
                edit_preview_url.set(url);
                status_msg.set("Teks/stempel berhasil ditambahkan ke semua halaman.".to_string());
            } else {
                status_msg.set("Gagal menambahkan teks ke PDF.".to_string());
            }
        });
    };

    let save_edited_pdf = move |_| {
        let Some(current_path) = edit_file_path() else {
            return;
        };
        spawn(async move {
            let save_target = tokio::task::spawn_blocking(|| {
                rfd::FileDialog::new()
                    .add_filter("PDF Document", &["pdf"])
                    .set_file_name("Dokumen_Diedit.pdf")
                    .save_file()
            })
            .await
            .unwrap_or(None);

            if let Some(dest) = save_target {
                match fs::copy(&current_path, &dest) {
                    Ok(_) => status_msg.set("Hasil edit PDF berhasil disimpan!".to_string()),
                    Err(e) => status_msg.set(format!("Gagal menyimpan file: {}", e)),
                }
            }
        });
    };

    let add_files = move |_| {
        spawn(async move {
            let paths = tokio::task::spawn_blocking(|| {
                rfd::FileDialog::new()
                    .add_filter("PDF Files", &["pdf"])
                    .pick_files()
            })
            .await
            .unwrap_or(None);

            if let Some(paths) = paths {
                let mut current_files = files.write();
                for path in paths {
                    if !current_files.contains(&path) {
                        current_files.push(path);
                    }
                }
                status_msg.set(format!(
                    "Berhasil menambahkan file. Total: {} file.",
                    current_files.len()
                ));
            }
        });
    };

    let add_folder = move |_| {
        spawn(async move {
            let folder = tokio::task::spawn_blocking(|| rfd::FileDialog::new().pick_folder())
                .await
                .unwrap_or(None);

            if let Some(dir_path) = folder {
                let mut found_pdfs = Vec::new();
                if let Ok(entries) = fs::read_dir(&dir_path) {
                    for entry in entries.flatten() {
                        let path = entry.path();
                        if path.is_file() {
                            if let Some(ext) = path.extension() {
                                if ext.eq_ignore_ascii_case("pdf") {
                                    found_pdfs.push(path);
                                }
                            }
                        }
                    }
                }
                found_pdfs.sort();

                let mut current_files = files.write();
                let mut added_count = 0;
                for pdf in found_pdfs {
                    if !current_files.contains(&pdf) {
                        current_files.push(pdf);
                        added_count += 1;
                    }
                }
                status_msg.set(format!(
                    "Menambahkan {} file PDF dari folder. Total: {} file.",
                    added_count,
                    current_files.len()
                ));
            }
        });
    };

    let move_up = move |_| {
        if let Some(idx) = selected_idx() {
            if idx > 0 {
                files.write().swap(idx, idx - 1);
                selected_idx.set(Some(idx - 1));
            }
        }
    };

    let move_down = move |_| {
        if let Some(idx) = selected_idx() {
            let len = files.read().len();
            if idx + 1 < len {
                files.write().swap(idx, idx + 1);
                selected_idx.set(Some(idx + 1));
            }
        }
    };

    let remove_selected = move |_| {
        if let Some(idx) = selected_idx() {
            let mut list = files.write();
            if idx < list.len() {
                list.remove(idx);
                if list.is_empty() {
                    selected_idx.set(None);
                } else if idx >= list.len() {
                    selected_idx.set(Some(list.len() - 1));
                }
                status_msg.set(format!("Item dihapus. Sisa: {} file.", list.len()));
            }
        }
    };

    let clear_files = move |_| {
        files.write().clear();
        selected_idx.set(None);
        status_msg.set("Daftar antrean dibersihkan.".to_string());
    };

    let handle_merge = move |_| {
        let file_list = files.read().clone();
        let compress_flag = *auto_compress.read();

        if file_list.is_empty() {
            status_msg.set("Pilih minimal satu file PDF terlebih dahulu!".to_string());
            return;
        }

        spawn(async move {
            let save_path = tokio::task::spawn_blocking(|| {
                rfd::FileDialog::new()
                    .add_filter("PDF Document", &["pdf"])
                    .set_file_name("Hasil_Gabungan.pdf")
                    .save_file()
            })
            .await
            .unwrap_or(None);

            if let Some(output_path) = save_path {
                is_processing.set(true);
                is_success.set(false);
                status_msg.set("Memproses penggabungan PDF...".to_string());

                let total_input_bytes: u64 = file_list
                    .iter()
                    .filter_map(|p| fs::metadata(p).ok().map(|m| m.len()))
                    .sum();

                let out_clone = output_path.clone();
                let result = tokio::task::spawn_blocking(move || {
                    merge_pdf_files(&file_list, out_clone, compress_flag)
                })
                .await;

                is_processing.set(false);
                match result {
                    Ok(Ok(_)) => {
                        let out_bytes = fs::metadata(&output_path).map(|m| m.len()).unwrap_or(0);
                        let in_mb = total_input_bytes as f64 / (1024.0 * 1024.0);
                        let out_mb = out_bytes as f64 / (1024.0 * 1024.0);

                        is_success.set(true);

                        let msg = if compress_flag {
                            format!(
                                "Selesai & terkompresi! ({:.2} MB -> {:.2} MB)",
                                in_mb, out_mb
                            )
                        } else {
                            format!("Penggabungan berhasil disimpan! (Ukuran: {:.2} MB)", out_mb)
                        };

                        status_msg.set(msg.clone());
                        trigger_success_feedback("Patchuri PDF Studio", &msg);
                    }
                    Ok(Err(e)) => {
                        is_success.set(false);
                        status_msg.set(format!("Gagal menggabungkan PDF: {}", e));
                    }
                    Err(e) => {
                        is_success.set(false);
                        status_msg.set(format!("Error thread sistem: {}", e));
                    }
                }
            }
        });
    };

    let file_count = files.read().len();
    let current_selected = selected_idx();

    rsx! {
        style { {CSS_STYLE} }

        div { class: "app-container",
            // Header Utama Aksen Merah PDF
            div { class: "app-header",
                div {
                    h1 { class: "app-title", "Patchuri PDF Studio" }
                    p { class: "app-subtitle", "Professional Rust-Powered PDF Utility Suite" }
                }
                div {
                    span { class: "badge", "v0.1.0" }
                }
            }

            // Navigasi Tab Fitur
            div { class: "nav-tabs",
                button {
                    class: if active_tab() == "read_edit" { "tab-btn active" } else { "tab-btn" },
                    onclick: move |_| active_tab.set("read_edit".to_string()),
                    "Read & Edit"
                }
                button {
                    class: if active_tab() == "gabung" { "tab-btn active" } else { "tab-btn" },
                    onclick: move |_| active_tab.set("gabung".to_string()),
                    "Gabung PDF"
                }
                button {
                    class: if active_tab() == "konversi" { "tab-btn active" } else { "tab-btn" },
                    onclick: move |_| active_tab.set("konversi".to_string()),
                    "Konversi"
                }
                button {
                    class: if active_tab() == "splitter" { "tab-btn active" } else { "tab-btn" },
                    onclick: move |_| active_tab.set("splitter".to_string()),
                    "Splitter"
                }
                button {
                    class: if active_tab() == "kompresor" { "tab-btn active" } else { "tab-btn" },
                    onclick: move |_| active_tab.set("kompresor".to_string()),
                    "Kompresor"
                }
            }

            // Konten Utama
            div { class: "content-body",
                if active_tab() == "gabung" {
                    div { class: "merger-layout",
                        // Baris Judul & Counter
                        div { class: "section-header",
                            span { class: "section-title", "Daftar Antrean Dokumen PDF" }
                            span { class: "file-counter", "{file_count} file dipilih" }
                        }

                        // Kotak Antrean Dokumen / Dropzone
                        div { class: "queue-box",
                            if file_count == 0 {
                                div { class: "empty-state",
                                    svg {
                                        width: "44",
                                        height: "44",
                                        view_box: "0 0 24 24",
                                        fill: "none",
                                        stroke: "#64748b",
                                        stroke_width: "1.8",
                                        stroke_linecap: "round",
                                        stroke_linejoin: "round",
                                        path { d: "M14 2H6a2 2 0 0 0-2 2v16a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2V8z" }
                                        polyline { points: "14 2 14 8 20 8" }
                                        text { x: "7", y: "16", font_size: "5.5", font_weight: "bold", fill: "#64748b", stroke: "none", "PDF" }
                                    }
                                    p { class: "empty-primary", "Belum ada file PDF dipilih." }
                                    p { class: "empty-secondary", "Klik tombol tambah (+) atau Pilih Folder di bawah." }
                                }
                            } else {
                                for (index, file) in files.read().iter().enumerate() {
                                    div {
                                        class: if current_selected == Some(index) { "file-item selected" } else { "file-item" },
                                        onclick: move |_| selected_idx.set(Some(index)),
                                        div { class: "file-info-left",
                                            span { class: "file-index", "{index + 1}" }
                                            span { class: "file-name",
                                                "{file.file_name().unwrap_or_default().to_string_lossy()}"
                                            }
                                        }
                                        span { class: "file-path",
                                            "{file.display()}"
                                        }
                                    }
                                }
                            }
                        }

                        // Toolbar Kontrol Bawah (Kiri: Tambah & Folder | Kanan: Naik, Turun, Hapus, Bersihkan)
                        div { class: "toolbar-row",
                            div { class: "toolbar-left",
                                button {
                                    class: "btn-icon-primary",
                                    title: "Tambah File PDF",
                                    onclick: add_files,
                                    "+"
                                }
                                button {
                                    class: "btn-outline",
                                    onclick: add_folder,
                                    "Pilih Folder"
                                }
                            }

                            div { class: "toolbar-right",
                                button {
                                    class: "btn-tool btn-tool-icon",
                                    title: "Geser Naik",
                                    disabled: current_selected.is_none() || current_selected == Some(0),
                                    onclick: move_up,
                                    svg {
                                        width: "16",
                                        height: "16",
                                        view_box: "0 0 24 24",
                                        fill: "none",
                                        stroke: "currentColor",
                                        stroke_width: "2",
                                        stroke_linecap: "round",
                                        stroke_linejoin: "round",
                                        line { x1: "12", y1: "19", x2: "12", y2: "5" }
                                        polyline { points: "5 12 12 5 19 12" }
                                    }
                                }
                                button {
                                    class: "btn-tool btn-tool-icon",
                                    title: "Geser Turun",
                                    disabled: current_selected.is_none() || current_selected == Some(file_count.saturating_sub(1)),
                                    onclick: move_down,
                                    svg {
                                        width: "16",
                                        height: "16",
                                        view_box: "0 0 24 24",
                                        fill: "none",
                                        stroke: "currentColor",
                                        stroke_width: "2",
                                        stroke_linecap: "round",
                                        stroke_linejoin: "round",
                                        line { x1: "12", y1: "5", x2: "12", y2: "19" }
                                        polyline { points: "19 12 12 19 5 12" }
                                    }
                                }
                                button {
                                    class: "btn-tool btn-tool-icon btn-tool-danger",
                                    title: "Hapus Item Terpilih",
                                    disabled: current_selected.is_none(),
                                    onclick: remove_selected,
                                    svg {
                                        width: "16",
                                        height: "16",
                                        view_box: "0 0 24 24",
                                        fill: "none",
                                        stroke: "currentColor",
                                        stroke_width: "2",
                                        stroke_linecap: "round",
                                        stroke_linejoin: "round",
                                        polyline { points: "3 6 5 6 21 6" }
                                        path { d: "M19 6v14a2 2 0 0 1-2 2H7a2 2 0 0 1-2-2V6m3 0V4a2 2 0 0 1 2-2h4a2 2 0 0 1 2 2v2" }
                                        line { x1: "10", y1: "11", x2: "10", y2: "17" }
                                        line { x1: "14", y1: "11", x2: "14", y2: "17" }
                                    }
                                }
                                button {
                                    class: "btn-outline",
                                    disabled: file_count == 0,
                                    onclick: clear_files,
                                    "Bersihkan"
                                }
                            }
                        }

                        // Kotak Opsi Kompresi Otomatis
                        label { class: "option-card",
                            input {
                                r#type: "checkbox",
                                class: "option-checkbox",
                                checked: "{auto_compress}",
                                onchange: move |evt| auto_compress.set(evt.checked()),
                            }
                            span { class: "option-label", "Kompres file PDF otomatis setelah digabungkan" }
                        }

                        // Tombol Eksekusi Utama
                        div { class: "submit-row",
                            button {
                                class: "btn-submit-red",
                                disabled: file_count == 0 || is_processing(),
                                onclick: handle_merge,
                                if is_processing() { "Memproses..." } else { "Simpan & Gabungkan" }
                            }
                        }
                    }
                } else if active_tab() == "read_edit" {
                    div { class: "editor-grid",
                        // Panel Kiri: PDF Reader / Live Preview
                        div { class: "pdf-viewer-pane",
                            if let Some(url) = edit_preview_url() {
                                iframe {
                                    src: "{url}",
                                    class: "pdf-iframe",
                                }
                            } else {
                                div { class: "empty-state",
                                    p { class: "empty-primary", "Belum ada dokumen PDF dibuka." }
                                    p { class: "empty-secondary", "Klik tombol Buka File PDF di panel kanan untuk membaca & mengedit." }
                                }
                            }
                        }

                        // Panel Kanan: Alat Edit PDF
                        div { class: "editor-sidebar",
                            button {
                                class: "btn-submit-red",
                                style: "width: 100%; justify-content: center;",
                                onclick: open_edit_pdf,
                                "Buka File PDF"
                            }

                            if edit_file_path().is_some() {
                                div { class: "tool-group",
                                    span { class: "tool-group-title", "Kelola Halaman (Total: {edit_total_pages()} hal)" }
                                    label { class: "input-label", "Target Halaman (0 = Semua Halaman)" }
                                    input {
                                        r#type: "number",
                                        min: "0",
                                        max: "{edit_total_pages()}",
                                        class: "text-input",
                                        value: "{edit_target_page()}",
                                        oninput: move |evt| {
                                            if let Ok(val) = evt.value().parse::<u32>() {
                                                edit_target_page.set(val);
                                            }
                                        }
                                    }

                                    div { style: "display: flex; gap: 8px; margin-top: 8px;",
                                        button {
                                            class: "btn-outline",
                                            style: "flex: 1; justify-content: center;",
                                            disabled: is_processing(),
                                            onclick: move |_| apply_rotate(-90),
                                            "Putar -90"
                                        }
                                        button {
                                            class: "btn-outline",
                                            style: "flex: 1; justify-content: center;",
                                            disabled: is_processing(),
                                            onclick: move |_| apply_rotate(90),
                                            "Putar +90"
                                        }
                                    }

                                    button {
                                        class: "btn-tool btn-tool-danger",
                                        style: "width: 100%; margin-top: 8px;",
                                        disabled: is_processing() || edit_target_page() == 0,
                                        onclick: apply_delete_page,
                                        "Hapus Halaman Terpilih"
                                    }
                                }

                                div { class: "tool-group",
                                    span { class: "tool-group-title", "Sisipkan Teks / Stempel" }
                                    label { class: "input-label", "Teks Stempel (Merah)" }
                                    input {
                                        r#type: "text",
                                        class: "text-input",
                                        value: "{watermark_text()}",
                                        oninput: move |evt| watermark_text.set(evt.value()),
                                    }

                                    div { style: "display: flex; gap: 8px; margin-top: 8px;",
                                        div { style: "flex: 1;",
                                            label { class: "input-label", "Posisi X" }
                                            input {
                                                r#type: "number",
                                                class: "text-input",
                                                value: "{watermark_x()}",
                                                oninput: move |evt| {
                                                    if let Ok(v) = evt.value().parse::<f32>() {
                                                        watermark_x.set(v);
                                                    }
                                                }
                                            }
                                        }
                                        div { style: "flex: 1;",
                                            label { class: "input-label", "Posisi Y" }
                                            input {
                                                r#type: "number",
                                                class: "text-input",
                                                value: "{watermark_y()}",
                                                oninput: move |evt| {
                                                    if let Ok(v) = evt.value().parse::<f32>() {
                                                        watermark_y.set(v);
                                                    }
                                                }
                                            }
                                        }
                                    }

                                    button {
                                        class: "btn-outline",
                                        style: "width: 100%; justify-content: center; margin-top: 8px;",
                                        disabled: is_processing(),
                                        onclick: apply_watermark,
                                        "Terapkan Teks ke PDF"
                                    }
                                }

                                button {
                                    class: "btn-submit-red",
                                    style: "width: 100%; margin-top: auto;",
                                    disabled: is_processing(),
                                    onclick: save_edited_pdf,
                                    "Simpan Hasil Edit"
                                }
                            }
                        }
                    }
                } else {
                    div { class: "empty-state",
                        h3 { color: "#334155", margin_bottom: "8px", "Fitur Dalam Pengembangan" }
                        p { "Modul {active_tab()} akan segera hadir pada pembaruan berikutnya." }
                    }
                }

                // Footer Status Bar
                // Footer Status Bar
                div { class: "footer-status",
                    div { class: "status-indicator",
                        if is_success() {
                            svg {
                                width: "18",
                                height: "18",
                                view_box: "0 0 24 24",
                                fill: "none",
                                stroke: "#16a34a",
                                stroke_width: "2.5",
                                stroke_linecap: "round",
                                stroke_linejoin: "round",
                                circle { cx: "12", cy: "12", r: "10", fill: "#dcfce7" }
                                polyline { points: "9 12 11.5 14.5 15.5 9.5" }
                            }
                            span { class: "status-text-success", "{status_msg}" }
                        } else {
                            span { "Status: {status_msg}" }
                        }
                    }
                    span { color: "#94a3b8", "Copyright 2026 | Patchuri PDF Studio" }
                }
            }
        }
    }
}
