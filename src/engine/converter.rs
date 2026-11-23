use lopdf::{dictionary, Document, Object, Stream};
use std::fs;
use std::path::{Path, PathBuf};

/// Konversi gambar (PNG, JPG, JPEG, WEBP, BMP) menjadi objek Document PDF
pub fn image_to_pdf_document(image_path: &Path) -> Result<Document, Box<dyn std::error::Error + Send + Sync>> {
    let img = image::open(image_path)?;
    let (width, height) = (img.width(), img.height());
    let rgb_img = img.into_rgb8();
    let raw_bytes = rgb_img.into_raw();

    let mut doc = Document::with_version("1.5");
    let pages_id = doc.new_object_id();

    let img_dict = dictionary! {
        "Type" => "XObject",
        "Subtype" => "Image",
        "Width" => width as i64,
        "Height" => height as i64,
        "ColorSpace" => "DeviceRGB",
        "BitsPerComponent" => 8,
    };
    let img_stream = Stream::new(img_dict, raw_bytes);
    let img_id = doc.add_object(img_stream);

    let content_ops = format!("q {} 0 0 {} 0 0 cm /Im0 Do Q", width, height);
    let content_stream = Stream::new(dictionary! {}, content_ops.into_bytes());
    let content_id = doc.add_object(content_stream);

    let page_dict = dictionary! {
        "Type" => "Page",
        "Parent" => pages_id,
        "MediaBox" => vec![0.into(), 0.into(), (width as f64).into(), (height as f64).into()],
        "Contents" => content_id,
        "Resources" => dictionary! {
            "XObject" => dictionary! {
                "Im0" => img_id,
            },
        },
    };
    let page_id = doc.add_object(page_dict);

    let pages_dict = dictionary! {
        "Type" => "Pages",
        "Kids" => vec![page_id.into()],
        "Count" => 1,
    };
    doc.objects.insert(pages_id, Object::Dictionary(pages_dict));

    let catalog_id = doc.new_object_id();
    let catalog_dict = dictionary! {
        "Type" => "Catalog",
        "Pages" => pages_id,
    };
    doc.objects.insert(catalog_id, Object::Dictionary(catalog_dict));
    doc.trailer.set("Root", catalog_id);

    doc.compress();

    Ok(doc)
}

/// Konversi berkas Office (.docx, .doc, .pptx, .ppt, .xlsx, .xls) ke PDF melalui Windows COM
#[cfg(target_os = "windows")]
pub fn convert_office_to_pdf(input_path: &Path, output_path: &Path) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    use std::os::windows::process::CommandExt;
    const CREATE_NO_WINDOW: u32 = 0x08000000;

    let ext = input_path
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_lowercase();

    let in_str = input_path.to_string_lossy().replace('\'', "''");
    let out_str = output_path.to_string_lossy().replace('\'', "''");

    let script = match ext.as_str() {
        "docx" | "doc" => format!(
            "$word = New-Object -ComObject Word.Application; $word.Visible = $false; \
             try {{ $doc = $word.Documents.Open('{}'); $doc.SaveAs([ref]'{}', [ref]17); $doc.Close(); }} \
             finally {{ $word.Quit(); }}",
            in_str, out_str
        ),
        "pptx" | "ppt" => format!(
            "$ppt = New-Object -ComObject PowerPoint.Application; \
             try {{ $pres = $ppt.Presentations.Open('{}', [Microsoft.Office.Core.MsoTriState]::msoTrue, [Microsoft.Office.Core.MsoTriState]::msoFalse, [Microsoft.Office.Core.MsoTriState]::msoFalse); $pres.SaveAs('{}', 32); $pres.Close(); }} \
             finally {{ $ppt.Quit(); }}",
            in_str, out_str
        ),
        "xlsx" | "xls" => format!(
            "$xl = New-Object -ComObject Excel.Application; $xl.Visible = $false; \
             try {{ $wb = $xl.Workbooks.Open('{}'); $wb.ExportAsFixedFormat(0, '{}'); $wb.Close($false); }} \
             finally {{ $xl.Quit(); }}",
            in_str, out_str
        ),
        _ => return Err("Format office tidak didukung".into()),
    };

    let status = std::process::Command::new("powershell.exe")
        .args(["-NoProfile", "-WindowStyle", "Hidden", "-Command", &script])
        .creation_flags(CREATE_NO_WINDOW)
        .status()?;

    if status.success() && output_path.exists() {
        Ok(())
    } else {
        Err("Gagal mengonversi file Office ke PDF via Windows COM".into())
    }
}

/// Konversi file PDF ke DOCX melalui Microsoft Word COM (jika terpasang di sistem)
#[cfg(target_os = "windows")]
pub fn convert_pdf_to_docx(input_path: &Path, output_path: &Path) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    use std::os::windows::process::CommandExt;
    const CREATE_NO_WINDOW: u32 = 0x08000000;

    let in_str = input_path.to_string_lossy().replace('\'', "''");
    let out_str = output_path.to_string_lossy().replace('\'', "''");

    let script = format!(
        "$word = New-Object -ComObject Word.Application; $word.Visible = $false; \
         try {{ $doc = $word.Documents.Open('{}'); $doc.SaveAs([ref]'{}', [ref]16); $doc.Close(); }} \
         finally {{ $word.Quit(); }}",
        in_str, out_str
    );

    let status = std::process::Command::new("powershell.exe")
        .args(["-NoProfile", "-WindowStyle", "Hidden", "-Command", &script])
        .creation_flags(CREATE_NO_WINDOW)
        .status()?;

    if status.success() && output_path.exists() {
        Ok(())
    } else {
        Err("Gagal mengonversi file PDF ke Word. Pastikan Microsoft Word terpasang di sistem.".into())
    }
}

/// Konversi satu file apa pun (Gambar, PDF, atau Office) menjadi file PDF individual
pub fn convert_single_file_to_pdf(
    input_path: &Path,
    output_path: &Path,
) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let ext = input_path
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_lowercase();

    match ext.as_str() {
        "pdf" => {
            fs::copy(input_path, output_path)?;
            Ok(())
        }
        "jpg" | "jpeg" | "png" | "webp" | "bmp" => {
            let mut doc = image_to_pdf_document(input_path)?;
            doc.save(output_path)?;
            Ok(())
        }
        #[cfg(target_os = "windows")]
        "docx" | "doc" | "pptx" | "ppt" | "xlsx" | "xls" => {
            convert_office_to_pdf(input_path, output_path)
        }
        _ => Err(format!("Ekstensi .{} belum didukung untuk konversi", ext).into()),
    }
}

/// Konversi kumpulan file dengan opsi penggabungan (merge) dan kompresi
pub fn convert_and_process_files(
    input_paths: &[PathBuf],
    target_output_dir: &Path,
    merge_all: bool,
    auto_compress: bool,
    prefix_name: &str,
) -> Result<PathBuf, Box<dyn std::error::Error + Send + Sync>> {
    if input_paths.is_empty() {
        return Err("Tidak ada file yang dipilih untuk dikonversi.".into());
    }

    let temp_dir = std::env::temp_dir().join(format!("rshgw_pdf_conv_{}", std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH)?.as_millis()));
    fs::create_dir_all(&temp_dir)?;

    let mut intermediate_pdfs = Vec::new();

    for (i, p) in input_paths.iter().enumerate() {
        let temp_pdf = temp_dir.join(format!("conv_{:04}.pdf", i));
        if convert_single_file_to_pdf(p, &temp_pdf).is_ok() && temp_pdf.exists() {
            intermediate_pdfs.push(temp_pdf);
        }
    }

    if intermediate_pdfs.is_empty() {
        let _ = fs::remove_dir_all(&temp_dir);
        return Err("Tidak ada file yang berhasil dikonversi ke PDF.".into());
    }

    let prefix = if prefix_name.trim().is_empty() {
        "Konversi".to_string()
    } else {
        prefix_name.trim().to_string()
    };

    if merge_all {
        let final_name = format!("{}_Gabungan.pdf", prefix);
        let final_path = target_output_dir.join(final_name);
        crate::engine::merger::merge_pdf_files(&intermediate_pdfs, final_path.clone(), auto_compress)?;
        let _ = fs::remove_dir_all(&temp_dir);
        Ok(final_path)
    } else {
        // Simpan masing-masing PDF ke target_output_dir
        for (idx, p) in intermediate_pdfs.iter().enumerate() {
            let orig_stem = input_paths[idx]
                .file_stem()
                .map(|s| s.to_string_lossy().to_string())
                .unwrap_or_else(|| format!("file_{}", idx + 1));
            let out_name = format!("{}_{}.pdf", prefix, orig_stem);
            let out_dest = target_output_dir.join(out_name);
            let _ = fs::copy(p, out_dest);
        }
        let _ = fs::remove_dir_all(&temp_dir);
        Ok(target_output_dir.to_path_buf())
    }
}
