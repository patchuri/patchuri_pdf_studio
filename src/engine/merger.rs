use lopdf::{dictionary, Document, Object, ObjectId};
use rayon::prelude::*;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

pub fn merge_pdf_files<P: AsRef<Path>>(
    input_paths: &[P],
    output_path: P,
    auto_compress: bool,
) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    if input_paths.is_empty() {
        return Err("Tidak ada file PDF untuk digabungkan.".into());
    }

    let paths: Vec<PathBuf> = input_paths
        .iter()
        .map(|p| p.as_ref().to_path_buf())
        .collect();

    let loaded_docs: Result<Vec<Document>, String> = paths
        .par_iter()
        .map(|path| Document::load(path).map_err(|e| format!("Gagal membaca {:?}: {}", path, e)))
        .collect();

    let documents = loaded_docs?;

    let mut max_id = 1;
    let mut pagenum = 1;
    let mut documents_pages: BTreeMap<ObjectId, Object> = BTreeMap::new();
    let mut documents_objects: BTreeMap<ObjectId, Object> = BTreeMap::new();

    for mut doc in documents {
        let mut first = false;
        doc.renumber_objects_with(max_id);
        max_id = doc.max_id + 1;

        for (_, object_id) in doc.get_pages() {
            if !first {
                let bookmark = lopdf::Bookmark::new(
                    format!("Dokumen_{}", pagenum),
                    [0.0, 0.0, 1.0],
                    0,
                    object_id,
                );
                doc.add_bookmark(bookmark, None);
                first = true;
                pagenum += 1;
            }
            if let Ok(obj) = doc.get_object(object_id).cloned() {
                documents_pages.insert(object_id, obj);
            }
        }

        documents_objects.extend(doc.objects);
    }

    let mut merged_doc = Document::with_version("1.5");
    let pages_id = merged_doc.new_object_id();
    let mut kids = Vec::new();

    for (object_id, mut object) in documents_pages {
        if let Object::Dictionary(ref mut dict) = object {
            dict.set("Parent", pages_id);
        }
        merged_doc.objects.insert(object_id, object);
        kids.push(Object::Reference(object_id));
    }

    for (object_id, object) in documents_objects {
        merged_doc.objects.entry(object_id).or_insert(object);
    }

    let page_count = merged_doc
        .objects
        .iter()
        .filter(|(_, o)| {
            if let Object::Dictionary(d) = o {
                d.get(b"Type")
                    .and_then(|t| t.as_name())
                    .map(|n| n == b"Page")
                    .unwrap_or(false)
            } else {
                false
            }
        })
        .count() as i64;

    let pages_dict = dictionary! {
        "Type" => "Pages",
        "Kids" => kids,
        "Count" => page_count,
    };
    merged_doc
        .objects
        .insert(pages_id, Object::Dictionary(pages_dict));

    let catalog_id = merged_doc.add_object(dictionary! {
        "Type" => "Catalog",
        "Pages" => pages_id,
    });
    merged_doc.trailer.set("Root", catalog_id);
    merged_doc.max_id = max_id;

    if auto_compress {
        compress_document(&mut merged_doc);
    }

    merged_doc.save(output_path)?;
    Ok(())
}

pub fn compress_document(doc: &mut Document) {
    // Hapus objek yatim/tidak terpakai dari dokumen asal
    doc.prune_objects();
    // Hapus entry xref yang kosong dan rapikan nomor ID objek
    doc.delete_zero_length_streams();
    doc.renumber_objects();
    // Kompresi seluruh stream dengan FlateDecode (zlib)
    doc.compress();
}
