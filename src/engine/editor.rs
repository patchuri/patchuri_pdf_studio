use lopdf::content::{Content, Operation};
use lopdf::{dictionary, Document, Object};
use std::path::Path;

pub fn get_pdf_page_count<P: AsRef<Path>>(
    path: P,
) -> Result<usize, Box<dyn std::error::Error + Send + Sync>> {
    let doc = Document::load(path)?;
    Ok(doc.get_pages().len())
}

pub fn rotate_pdf_page<P: AsRef<Path>>(
    input_path: P,
    output_path: P,
    target_page: u32,
    angle_delta: i64,
) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let mut doc = Document::load(input_path)?;
    let pages = doc.get_pages();

    for (page_num, page_id) in pages {
        if target_page == 0 || page_num == target_page {
            if let Ok(Object::Dictionary(ref mut dict)) = doc.get_object_mut(page_id) {
                let current_rot = dict
                    .get(b"Rotate")
                    .ok()
                    .and_then(|obj| obj.as_i64().ok())
                    .unwrap_or(0);
                let new_rot = (current_rot + angle_delta).rem_euclid(360);
                dict.set("Rotate", Object::Integer(new_rot));
            }
        }
    }

    doc.save(output_path)?;
    Ok(())
}

pub fn delete_pdf_page<P: AsRef<Path>>(
    input_path: P,
    output_path: P,
    target_page: u32,
) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let mut doc = Document::load(input_path)?;
    let total_pages = doc.get_pages().len();

    if total_pages <= 1 {
        return Err("Dokumen minimal harus memiliki 1 halaman.".into());
    }
    if target_page == 0 || target_page as usize > total_pages {
        return Err("Nomor halaman tidak valid.".into());
    }

    doc.delete_pages(&[target_page]);
    doc.save(output_path)?;
    Ok(())
}

pub fn add_text_watermark<P: AsRef<Path>>(
    input_path: P,
    output_path: P,
    text: &str,
    target_page: u32,
    pos_x: f32,
    pos_y: f32,
    font_size: f32,
    color_rgb: (f32, f32, f32),
) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let mut doc = Document::load(input_path)?;
    let pages = doc.get_pages();

    let font_id = doc.add_object(dictionary! {
        "Type" => "Font",
        "Subtype" => "Type1",
        "BaseFont" => "Helvetica-Bold",
        "Encoding" => "WinAnsiEncoding",
    });

    for (page_num, page_id) in pages {
        if target_page != 0 && page_num != target_page {
            continue;
        }

        // Resolve Resources (inline dict, indirect reference, or missing)
        let res_ref_id = match doc.get_object(page_id) {
            Ok(Object::Dictionary(page_dict)) => match page_dict.get(b"Resources") {
                Ok(Object::Reference(id)) => Some(*id),
                _ => None,
            },
            _ => None,
        };

        if let Some(res_id) = res_ref_id {
            let font_ref_id = match doc.get_object(res_id) {
                Ok(Object::Dictionary(res_dict)) => match res_dict.get(b"Font") {
                    Ok(Object::Reference(fid)) => Some(*fid),
                    _ => None,
                },
                _ => None,
            };

            if let Some(fid) = font_ref_id {
                if let Ok(Object::Dictionary(ref mut font_dict)) = doc.get_object_mut(fid) {
                    font_dict.set("PatchXF1", font_id);
                }
            } else if let Ok(Object::Dictionary(ref mut res_dict)) = doc.get_object_mut(res_id) {
                if !res_dict.has(b"Font") {
                    res_dict.set(
                        "Font",
                        dictionary! {
                            "PatchXF1" => font_id,
                        },
                    );
                } else if let Ok(Object::Dictionary(ref mut font_dict)) = res_dict.get_mut(b"Font")
                {
                    font_dict.set("PatchXF1", font_id);
                }
            }
        } else if let Ok(Object::Dictionary(ref mut page_dict)) = doc.get_object_mut(page_id) {
            if !page_dict.has(b"Resources") {
                page_dict.set(
                    "Resources",
                    dictionary! {
                        "Font" => dictionary! {
                            "PatchXF1" => font_id,
                        }
                    },
                );
            } else if let Ok(Object::Dictionary(ref mut res_dict)) =
                page_dict.get_mut(b"Resources")
            {
                if !res_dict.has(b"Font") {
                    res_dict.set(
                        "Font",
                        dictionary! {
                            "PatchXF1" => font_id,
                        },
                    );
                } else if let Ok(Object::Dictionary(ref mut font_dict)) = res_dict.get_mut(b"Font")
                {
                    font_dict.set("PatchXF1", font_id);
                }
            }
        }

        let mut ops = vec![
            Operation::new("Q", vec![]),
            Operation::new("q", vec![]),
            Operation::new("BT", vec![]),
            Operation::new(
                "rg",
                vec![color_rgb.0.into(), color_rgb.1.into(), color_rgb.2.into()],
            ),
            Operation::new("Tf", vec!["PatchXF1".into(), font_size.into()]),
            Operation::new("Td", vec![pos_x.into(), pos_y.into()]),
            Operation::new("Tj", vec![Object::string_literal(text)]),
            Operation::new("ET", vec![]),
            Operation::new("Q", vec![]),
        ];

        // If the page has existing /Contents, wrap them in q ... Q so any unclosed CTM flip
        // (e.g. `1 0 0 -1 0 H cm` from Chrome/Skia/Qt PDFs) does not mirror our text.
        let existing_contents = match doc.get_object(page_id) {
            Ok(Object::Dictionary(page_dict)) => page_dict.get(b"Contents").ok().cloned(),
            _ => None,
        };

        if let Some(existing) = existing_contents {
            let q_stream_id = doc.add_object(lopdf::Stream::new(dictionary! {}, b"q\n".to_vec()));
            let content_bytes = Content { operations: ops }.encode()?;
            let wm_stream_id = doc.add_object(lopdf::Stream::new(dictionary! {}, content_bytes));

            let new_contents = match existing {
                Object::Array(mut arr) => {
                    arr.insert(0, Object::Reference(q_stream_id));
                    arr.push(Object::Reference(wm_stream_id));
                    Object::Array(arr)
                }
                other => Object::Array(vec![
                    Object::Reference(q_stream_id),
                    other,
                    Object::Reference(wm_stream_id),
                ]),
            };

            if let Ok(Object::Dictionary(ref mut page_dict)) = doc.get_object_mut(page_id) {
                page_dict.set("Contents", new_contents);
            }
        } else {
            // No existing contents: drop the leading Q
            ops.remove(0);
            let content_bytes = Content { operations: ops }.encode()?;
            doc.add_page_contents(page_id, content_bytes)?;
        }
    }

    doc.save(output_path)?;
    Ok(())
}
