use crate::engine::get_pdf_page_count;
use crate::{AppWindow, FileItem};
use i_slint_backend_winit::{
    winit::window::Icon as WinitIcon,
    WinitWindowAccessor,
};
use pdfium_render::prelude::*;
use slint::{ComponentHandle, Image, ModelRc, Rgba8Pixel, SharedPixelBuffer, VecModel};
use std::path::{Path, PathBuf};

pub fn get_pdfium() -> Option<Pdfium> {
    let bindings = Pdfium::bind_to_library(Pdfium::pdfium_platform_library_name_at_path("./"))
        .or_else(|_| {
            if let Ok(exe) = std::env::current_exe() {
                if let Some(parent) = exe.parent() {
                    return Pdfium::bind_to_library(parent.join("pdfium.dll"));
                }
            }
            Pdfium::bind_to_system_library()
        })
        .or_else(|_| Pdfium::bind_to_system_library())
        .ok()?;
    Some(Pdfium::new(bindings))
}

pub fn apply_native_window_icon(ui: &AppWindow) {
    let icon_bytes = include_bytes!("../assets/pdf.ico");
    if let Ok(img) = image::load_from_memory(icon_bytes) {
        let resized = img
            .resize_exact(32, 32, image::imageops::FilterType::Lanczos3)
            .into_rgba8();
        let (width, height) = resized.dimensions();
        let rgba_raw = resized.into_raw();

        let buffer = SharedPixelBuffer::<Rgba8Pixel>::clone_from_slice(&rgba_raw, width, height);
        ui.set_app_icon(Image::from_rgba8(buffer));

        if let Ok(winit_icon) = WinitIcon::from_rgba(rgba_raw, width, height) {
            let _ = ui.window().with_winit_window(|winit_win| {
                winit_win.set_window_icon(Some(winit_icon));
            });
        }
    }

    #[cfg(target_os = "windows")]
    {
        #[link(name = "dwmapi")]
        extern "system" {
            fn DwmSetWindowAttribute(
                hwnd: isize,
                dwAttribute: u32,
                pvAttribute: *const std::ffi::c_void,
                cbAttribute: u32,
            ) -> i32;
        }
        extern "system" {
            fn FindWindowW(lpClassName: *const u16, lpWindowName: *const u16) -> isize;
        }

        const DWMWA_BORDER_COLOR: u32 = 34;
        const DWMWA_CAPTION_COLOR: u32 = 35;
        const DWMWA_TEXT_COLOR: u32 = 36;

        let mut found_hwnd: isize = 0;

        let _ = ui.window().with_winit_window(|win| {
            use i_slint_backend_winit::winit::raw_window_handle::{HasWindowHandle, RawWindowHandle};
            if let Ok(handle) = win.window_handle() {
                if let RawWindowHandle::Win32(h) = handle.as_raw() {
                    found_hwnd = h.hwnd.get() as isize;
                }
            }
        });

        if found_hwnd == 0 {
            let title: Vec<u16> = "RSHGW PDF Studio\0".encode_utf16().collect();
            found_hwnd = unsafe { FindWindowW(std::ptr::null(), title.as_ptr()) };
        }

        if found_hwnd != 0 {
            unsafe {
                // COLORREF format is 0x00BBGGRR -> Red #DC2626 is 0x002626DC
                let caption_color: u32 = 0x002626DC;
                let text_color: u32 = 0x00FFFFFF; // White title text
                let border_color: u32 = 0x002626DC;

                let _ = DwmSetWindowAttribute(
                    found_hwnd,
                    DWMWA_CAPTION_COLOR,
                    &caption_color as *const _ as *const std::ffi::c_void,
                    std::mem::size_of::<u32>() as u32,
                );
                let _ = DwmSetWindowAttribute(
                    found_hwnd,
                    DWMWA_TEXT_COLOR,
                    &text_color as *const _ as *const std::ffi::c_void,
                    std::mem::size_of::<u32>() as u32,
                );
                let _ = DwmSetWindowAttribute(
                    found_hwnd,
                    DWMWA_BORDER_COLOR,
                    &border_color as *const _ as *const std::ffi::c_void,
                    std::mem::size_of::<u32>() as u32,
                );
            }
        }
    }
}

pub fn update_native_window_theme(ui: &AppWindow, theme: &str) {
    #[cfg(target_os = "windows")]
    {
        #[link(name = "dwmapi")]
        extern "system" {
            fn DwmSetWindowAttribute(
                hwnd: isize,
                dwAttribute: u32,
                pvAttribute: *const std::ffi::c_void,
                cbAttribute: u32,
            ) -> i32;
        }
        extern "system" {
            fn FindWindowW(lpClassName: *const u16, lpWindowName: *const u16) -> isize;
        }

        const DWMWA_BORDER_COLOR: u32 = 34;
        const DWMWA_CAPTION_COLOR: u32 = 35;
        const DWMWA_TEXT_COLOR: u32 = 36;

        let mut found_hwnd: isize = 0;

        let _ = ui.window().with_winit_window(|win| {
            use i_slint_backend_winit::winit::raw_window_handle::{HasWindowHandle, RawWindowHandle};
            if let Ok(handle) = win.window_handle() {
                if let RawWindowHandle::Win32(h) = handle.as_raw() {
                    found_hwnd = h.hwnd.get() as isize;
                }
            }
        });

        if found_hwnd == 0 {
            let title: Vec<u16> = "RSHGW PDF Studio\0".encode_utf16().collect();
            found_hwnd = unsafe { FindWindowW(std::ptr::null(), title.as_ptr()) };
        }

        if found_hwnd != 0 {
            unsafe {
                // COLORREF format is 0x00BBGGRR
                let caption_color: u32 = match theme {
                    "charcoal" => 0x00160D09,
                    "light" => 0x008A3A1E,
                    _ => 0x002626DC,
                };
                let text_color: u32 = 0x00FFFFFF;
                let border_color: u32 = caption_color;

                let _ = DwmSetWindowAttribute(
                    found_hwnd,
                    DWMWA_CAPTION_COLOR,
                    &caption_color as *const _ as *const std::ffi::c_void,
                    std::mem::size_of::<u32>() as u32,
                );
                let _ = DwmSetWindowAttribute(
                    found_hwnd,
                    DWMWA_TEXT_COLOR,
                    &text_color as *const _ as *const std::ffi::c_void,
                    std::mem::size_of::<u32>() as u32,
                );
                let _ = DwmSetWindowAttribute(
                    found_hwnd,
                    DWMWA_BORDER_COLOR,
                    &border_color as *const _ as *const std::ffi::c_void,
                    std::mem::size_of::<u32>() as u32,
                );
            }
        }
    }
}

pub fn render_pdf_page_to_slint_image(pdf_path: &Path, page_num: u32) -> Option<Image> {
    let pdfium = get_pdfium()?;
    let doc = pdfium.load_pdf_from_file(pdf_path, None).ok()?;

    let page_idx = page_num.saturating_sub(1) as u16;
    let page = doc.pages().get(page_idx).ok()?;
    let render_config = PdfRenderConfig::new()
        .set_target_width(1600)
        .set_maximum_height(2200);

    let bitmap = page.render_with_config(&render_config).ok()?;
    let rgba = bitmap.as_rgba_bytes();
    let width = bitmap.width() as u32;
    let height = bitmap.height() as u32;

    let buffer = SharedPixelBuffer::<Rgba8Pixel>::clone_from_slice(&rgba, width, height);
    Some(Image::from_rgba8(buffer))
}

pub fn render_pdf_page_with_rotation_to_slint_image(
    pdf_path: &Path,
    page_num: u32,
    rotation_deg: i64,
) -> Option<Image> {
    let pdfium = get_pdfium()?;
    let doc = pdfium.load_pdf_from_file(pdf_path, None).ok()?;

    let page_idx = page_num.saturating_sub(1) as u16;
    let page = doc.pages().get(page_idx).ok()?;
    let render_config = PdfRenderConfig::new()
        .set_target_width(1600)
        .set_maximum_height(2200);

    let bitmap = page.render_with_config(&render_config).ok()?;
    let rgba = bitmap.as_rgba_bytes();
    let width = bitmap.width() as u32;
    let height = bitmap.height() as u32;

    let rot = rotation_deg.rem_euclid(360);
    if rot == 0 {
        let buffer = SharedPixelBuffer::<Rgba8Pixel>::clone_from_slice(&rgba, width, height);
        Some(Image::from_rgba8(buffer))
    } else if let Some(img) = image::RgbaImage::from_raw(width, height, rgba.to_vec()) {
        let rotated = match rot {
            90 => image::imageops::rotate90(&img),
            180 => image::imageops::rotate180(&img),
            270 => image::imageops::rotate270(&img),
            _ => img,
        };
        let (w, h) = rotated.dimensions();
        let buffer = SharedPixelBuffer::<Rgba8Pixel>::clone_from_slice(&rotated.into_raw(), w, h);
        Some(Image::from_rgba8(buffer))
    } else {
        let buffer = SharedPixelBuffer::<Rgba8Pixel>::clone_from_slice(&rgba, width, height);
        Some(Image::from_rgba8(buffer))
    }
}

pub struct RawThumb {
    pub data: Vec<u8>,
    pub width: u32,
    pub height: u32,
}

pub fn render_all_thumbnails_raw(pdf_path: &Path, total_pages: u32) -> Vec<RawThumb> {
    if total_pages == 0 {
        return Vec::new();
    }

    let Some(pdfium) = get_pdfium() else {
        return Vec::new();
    };
    let Ok(doc) = pdfium.load_pdf_from_file(pdf_path, None) else {
        return Vec::new();
    };

    let config = PdfRenderConfig::new()
        .set_target_width(140)
        .set_maximum_height(200);

    let mut list = Vec::with_capacity(total_pages as usize);
    for idx in 0..total_pages {
        if let Ok(page) = doc.pages().get(idx as u16) {
            if let Ok(bitmap) = page.render_with_config(&config) {
                list.push(RawThumb {
                    data: bitmap.as_rgba_bytes().to_vec(),
                    width: bitmap.width() as u32,
                    height: bitmap.height() as u32,
                });
            }
        }
    }
    list
}

pub fn refresh_editor_view(ui: &AppWindow, pdf_path: &Path, active_page: u32) {
    let total = get_pdf_page_count(pdf_path).unwrap_or(0) as i32;
    let target_page = active_page.clamp(1, (total.max(1)) as u32);

    if let Some(img) = render_pdf_page_to_slint_image(pdf_path, target_page) {
        ui.set_preview_image(img);
    }
    ui.set_total_pages(total);
    ui.set_preview_page(target_page as i32);
    ui.set_target_page_str(target_page.to_string().into());

    let ui_weak = ui.as_weak();
    let path_clone = pdf_path.to_path_buf();
    let total_pages = total.max(0) as u32;

    std::thread::spawn(move || {
        let raw_thumbs = render_all_thumbnails_raw(&path_clone, total_pages);
        let _ = slint::invoke_from_event_loop(move || {
            if let Some(ui) = ui_weak.upgrade() {
                let images: Vec<Image> = raw_thumbs
                    .into_iter()
                    .map(|r| {
                        let buf = SharedPixelBuffer::<Rgba8Pixel>::clone_from_slice(
                            &r.data, r.width, r.height,
                        );
                        Image::from_rgba8(buf)
                    })
                    .collect();
                ui.set_page_thumbnails(ModelRc::new(VecModel::from(images)));
            }
        });
    });
}

pub fn trigger_success_feedback(title: &str, body: &str) {
    let title_clean = title.replace('\'', "''");
    let body_clean = body.replace('\'', "''");

    std::thread::spawn(move || {
        #[cfg(target_os = "windows")]
        {
            use std::os::windows::process::CommandExt;
            const CREATE_NO_WINDOW: u32 = 0x08000000;

            let _ = std::process::Command::new("rundll32.exe")
                .args(["user32.dll,MessageBeep", "0x00000040"])
                .creation_flags(CREATE_NO_WINDOW)
                .spawn();

            let ps_script = format!(
                "[Windows.UI.Notifications.ToastNotificationManager, Windows.UI.Notifications, ContentType = WindowsRuntime] > $null; \
                 $template = [Windows.UI.Notifications.ToastNotificationManager]::GetTemplateContent([Windows.UI.Notifications.ToastTemplateType]::ToastText02); \
                 $textNodes = $template.GetElementsByTagName('text'); \
                 $textNodes.Item(0).AppendChild($template.CreateTextNode('{}')) > $null; \
                 $textNodes.Item(1).AppendChild($template.CreateTextNode('{}')) > $null; \
                 $toast = [Windows.UI.Notifications.ToastNotification]::new($template); \
                 [Windows.UI.Notifications.ToastNotificationManager]::CreateToastNotifier('RSHGW PDF Studio').Show($toast);",
                title_clean, body_clean
            );

            let _ = std::process::Command::new("powershell.exe")
                .args(["-NoProfile", "-WindowStyle", "Hidden", "-Command", &ps_script])
                .creation_flags(CREATE_NO_WINDOW)
                .spawn();
        }
    });
}

pub fn sync_file_list_to_ui(ui: &AppWindow, paths: &[PathBuf]) {
    let items: Vec<FileItem> = paths
        .iter()
        .enumerate()
        .map(|(i, p)| FileItem {
            index: (i + 1) as i32,
            name: p
                .file_name()
                .unwrap_or_default()
                .to_string_lossy()
                .to_string()
                .into(),
            path: p.display().to_string().into(),
        })
        .collect();
    ui.set_file_list(ModelRc::new(VecModel::from(items)));
}

pub fn sync_convert_file_list_to_ui(ui: &AppWindow, paths: &[PathBuf]) {
    let items: Vec<FileItem> = paths
        .iter()
        .enumerate()
        .map(|(i, p)| FileItem {
            index: (i + 1) as i32,
            name: p
                .file_name()
                .unwrap_or_default()
                .to_string_lossy()
                .to_string()
                .into(),
            path: p.display().to_string().into(),
        })
        .collect();
    ui.set_convert_file_list(ModelRc::new(VecModel::from(items)));
}

pub fn is_convert_supported(p: &Path) -> bool {
    let Some(ext) = p.extension().and_then(|e| e.to_str()) else {
        return false;
    };
    matches!(
        ext.to_lowercase().as_str(),
        "pdf" | "jpg" | "jpeg" | "png" | "webp" | "bmp" | "docx" | "doc" | "pptx" | "ppt" | "xlsx" | "xls"
    )
}

pub fn collect_convert_files_recursive(dir: &Path, out: &mut Vec<PathBuf>) {
    if let Ok(entries) = std::fs::read_dir(dir) {
        for entry in entries.flatten() {
            let p = entry.path();
            if p.is_file() {
                if is_convert_supported(&p) {
                    out.push(p);
                }
            } else if p.is_dir() {
                collect_convert_files_recursive(&p, out);
            }
        }
    }
}

pub fn collect_pdf_files_recursive(dir: &Path, out: &mut Vec<PathBuf>) {
    if let Ok(entries) = std::fs::read_dir(dir) {
        for entry in entries.flatten() {
            let p = entry.path();
            if p.is_file() {
                if p.extension().map(|e| e.eq_ignore_ascii_case("pdf")).unwrap_or(false) {
                    out.push(p);
                }
            } else if p.is_dir() {
                collect_pdf_files_recursive(&p, out);
            }
        }
    }
}

pub fn get_window_state(ui: &AppWindow) -> (bool, bool) {
    let mut is_max = false;
    let mut is_full = false;
    let _ = ui.window().with_winit_window(|win| {
        is_max = win.is_maximized();
        is_full = win.fullscreen().is_some();
    });
    (is_max, is_full)
}

pub fn restore_window_state(ui: &AppWindow, was_max: bool, was_full: bool) {
    if was_max || was_full {
        let ui_weak = ui.as_weak();
        let _ = ui.window().with_winit_window(|win| {
            if was_full {
                win.set_fullscreen(Some(
                    i_slint_backend_winit::winit::window::Fullscreen::Borderless(None),
                ));
            } else if was_max {
                win.set_maximized(true);
            }
        });
        let _ = slint::invoke_from_event_loop(move || {
            if let Some(ui) = ui_weak.upgrade() {
                let _ = ui.window().with_winit_window(|win| {
                    if was_full {
                        win.set_fullscreen(Some(
                            i_slint_backend_winit::winit::window::Fullscreen::Borderless(None),
                        ));
                    } else if was_max {
                        win.set_maximized(true);
                    }
                });
            }
        });
    }
}

pub fn pick_file_dialog(ui: &AppWindow) -> Option<PathBuf> {
    let (was_max, was_full) = get_window_state(ui);
    let result = rfd::FileDialog::new()
        .add_filter("PDF Files", &["pdf"])
        .pick_file();
    restore_window_state(ui, was_max, was_full);
    result
}

pub fn pick_files_dialog(ui: &AppWindow) -> Option<Vec<PathBuf>> {
    let (was_max, was_full) = get_window_state(ui);
    let result = rfd::FileDialog::new()
        .add_filter("PDF Files", &["pdf"])
        .pick_files();
    restore_window_state(ui, was_max, was_full);
    result
}

pub fn pick_folder_dialog(ui: &AppWindow) -> Option<PathBuf> {
    let (was_max, was_full) = get_window_state(ui);
    let result = rfd::FileDialog::new().pick_folder();
    restore_window_state(ui, was_max, was_full);
    result
}

pub fn pick_convert_files_dialog(ui: &AppWindow) -> Option<Vec<PathBuf>> {
    let (was_max, was_full) = get_window_state(ui);
    let result = rfd::FileDialog::new()
        .add_filter(
            "Semua Format Didukung",
            &[
                "pdf", "jpg", "jpeg", "png", "webp", "bmp", "docx", "doc", "pptx", "ppt", "xlsx",
                "xls",
            ],
        )
        .add_filter("Gambar", &["jpg", "jpeg", "png", "webp", "bmp"])
        .add_filter("Dokumen Office", &["docx", "doc", "pptx", "ppt", "xlsx", "xls"])
        .add_filter("PDF", &["pdf"])
        .pick_files();
    restore_window_state(ui, was_max, was_full);
    result
}

pub fn save_file_dialog(ui: &AppWindow, default_name: &str) -> Option<PathBuf> {
    let (was_max, was_full) = get_window_state(ui);
    let result = rfd::FileDialog::new()
        .add_filter("PDF Document", &["pdf"])
        .set_file_name(default_name)
        .save_file();
    restore_window_state(ui, was_max, was_full);
    result
}
