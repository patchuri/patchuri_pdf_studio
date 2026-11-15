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
    pos_x: f32,
    pos_y: f32,
    font_size: f32,
) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let mut doc = Document::load(input_path)?;
    let pages = doc.get_pages();

    let font_id = doc.add_object(dictionary! {
        "Type" => "Font",
        "Subtype" => "Type1",
        "BaseFont" => "Helvetica-Bold",
    });

    for (_page_num, page_id) in pages {
        if let Ok(Object::Dictionary(ref mut page_dict)) = doc.get_object_mut(page_id) {
            if !page_dict.has(b"Resources") {
                page_dict.set(
                    "Resources",
                    dictionary! {
                        "Font" => dictionary! {
                            "F1" => font_id,
                        }
                    },
                );
            } else if let Ok(Object::Dictionary(ref mut res_dict)) = page_dict.get_mut(b"Resources")
            {
                if !res_dict.has(b"Font") {
                    res_dict.set(
                        "Font",
                        dictionary! {
                            "F1" => font_id,
                        },
                    );
                } else if let Ok(Object::Dictionary(ref mut font_dict)) = res_dict.get_mut(b"Font")
                {
                    font_dict.set("F1", font_id);
                }
            }
        }

        let content = Content {
            operations: vec![
                Operation::new("q", vec![]),
                Operation::new("BT", vec![]),
                Operation::new("rg", vec![0.85.into(), 0.15.into(), 0.15.into()]),
                Operation::new("Tf", vec!["F1".into(), font_size.into()]),
                Operation::new("Td", vec![pos_x.into(), pos_y.into()]),
                Operation::new("Tj", vec![Object::string_literal(text)]),
                Operation::new("ET", vec![]),
                Operation::new("Q", vec![]),
            ],
        };

        let content_bytes = content.encode()?;
        doc.add_page_contents(page_id, content_bytes)?;
    }

    doc.save(output_path)?;
    Ok(())
}
