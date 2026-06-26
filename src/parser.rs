use crate::error::{PdfError, Result};
use lopdf::{Document as PdfDocument, Object, ObjectId};
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct Metadata {
    pub title: Option<String>,
    pub author: Option<String>,
    pub subject: Option<String>,
    pub keywords: Option<String>,
    pub creator: Option<String>,
    pub producer: Option<String>,
    pub creation_date: Option<String>,
    pub mod_date: Option<String>,
    pub pdf_version: String,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct PageInfo {
    pub page_number: u32,
    pub text_content: String,
    pub char_count: usize,
    pub word_count: usize,
    pub fonts_used: Vec<String>,
    pub image_count: usize,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct FontInfo {
    pub name: String,
    pub font_type: String,
    pub encoding: Option<String>,
    pub embedded: bool,
    pub pages_used: Vec<u32>,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct ImageInfo {
    pub object_id: String,
    pub width: Option<u32>,
    pub height: Option<u32>,
    pub color_space: Option<String>,
    pub bpc: Option<u32>,
    pub page_number: u32,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct ObjectSummary {
    pub total_objects: usize,
    pub stream_objects: usize,
    pub compressed_objects: usize,
    pub font_objects: usize,
    pub image_objects: usize,
    pub page_objects: usize,
    pub catalog_objects: usize,
    pub xref_entries: usize,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct Document {
    pub path: PathBuf,
    pub file_name: String,
    pub file_size: u64,
    pub metadata: Metadata,
    pub pages: Vec<PageInfo>,
    pub fonts: Vec<FontInfo>,
    pub images: Vec<ImageInfo>,
    pub object_summary: ObjectSummary,
}

fn get_dict_string(dict: &lopdf::Dictionary, key: &[u8]) -> Option<String> {
    dict.get(key).ok().and_then(|obj| match obj {
        Object::String(s, _) => String::from_utf8(s.clone()).ok(),
        Object::Name(name) => String::from_utf8(name.clone()).ok(),
        _ => None,
    })
}

fn extract_date_string(dict: &lopdf::Dictionary, key: &[u8]) -> Option<String> {
    dict.get(key).ok().and_then(|obj| match obj {
        Object::String(s, _) => String::from_utf8(s.clone()).ok(),
        _ => None,
    })
}

fn extract_pages(doc: &PdfDocument) -> Result<Vec<PageInfo>> {
    let mut pages = Vec::new();
    let page_map = doc.get_pages();
    let page_count = page_map.len() as u32;
    let mut page_nums: Vec<u32> = page_map.keys().copied().collect();
    page_nums.sort();

    for page_num in &page_nums {
        if let Some(&page_id) = page_map.get(page_num) {
            let text_content = match doc.get_page_content(page_id) {
                Ok(content) => extract_text_from_content(&content),
                Err(_) => String::new(),
            };
            let fonts = extract_page_fonts(doc, page_id);
            let images = count_page_images(doc, page_id);
            let char_count = text_content.chars().count();
            let word_count = text_content
                .split_whitespace()
                .filter(|w| !w.is_empty() && w.chars().any(|c| c.is_alphanumeric()))
                .count();
            pages.push(PageInfo {
                page_number: *page_num,
                text_content,
                char_count,
                word_count,
                fonts_used: fonts,
                image_count: images,
            });
        }
    }
    if pages.is_empty() {
        for i in 1..=page_count {
            pages.push(PageInfo {
                page_number: i,
                text_content: String::new(),
                char_count: 0,
                word_count: 0,
                fonts_used: Vec::new(),
                image_count: 0,
            });
        }
    }
    Ok(pages)
}

fn extract_text_from_content(content: &[u8]) -> String {
    use std::str;
    let content_str = match str::from_utf8(content) {
        Ok(s) => s.to_string(),
        Err(_) => return String::new(),
    };
    let mut result = String::new();

    for line in content_str.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        // Skip lines that don't contain text showing operators
        if !trimmed.contains("Tj") && !trimmed.contains("TJ") {
            continue;
        }

        // Handle Tj operator: (text) Tj
        // Find all parenthesized text followed by Tj
        let mut search_start = 0;
        while let Some(paren_start) = trimmed[search_start..].find('(') {
            let abs_start = search_start + paren_start;
            if let Some(paren_end) = trimmed[abs_start + 1..].find(')') {
                let abs_end = abs_start + 1 + paren_end;
                let text_content = &trimmed[abs_start + 1..abs_end];

                // Check if this is followed by Tj
                let after_paren = &trimmed[abs_end + 1..].trim_start();
                if after_paren.starts_with("Tj") || after_paren.starts_with("TJ") {
                    let decoded = decode_pdf_string(text_content);
                    if !decoded.is_empty() {
                        if !result.is_empty() {
                            result.push(' ');
                        }
                        result.push_str(&decoded);
                    }
                } else if after_paren.starts_with('\'') || after_paren.starts_with('\"') {
                    // String operators: ' and "
                    let decoded = decode_pdf_string(text_content);
                    if !decoded.is_empty() {
                        if !result.is_empty() {
                            result.push(' ');
                        }
                        result.push_str(&decoded);
                    }
                }
                search_start = abs_end + 1;
            } else {
                break;
            }
        }
    }
    result
}

fn decode_pdf_string(s: &str) -> String {
    let mut result = String::new();
    let mut chars = s.chars();
    while let Some(c) = chars.next() {
        if c == '\\' {
            match chars.next() {
                Some('n') => result.push('\n'),
                Some('r') => result.push('\r'),
                Some('t') => result.push('\t'),
                Some('(') => result.push('('),
                Some(')') => result.push(')'),
                Some('\\') => result.push('\\'),
                Some(c2) => {
                    result.push('\\');
                    result.push(c2);
                }
                None => result.push('\\'),
            }
        } else {
            result.push(c);
        }
    }
    result
}

fn extract_page_fonts(doc: &PdfDocument, page_id: ObjectId) -> Vec<String> {
    let mut fonts = Vec::new();
    if let Ok((Some(resources), _)) = doc.get_page_resources(page_id) {
        if let Ok(font_dict) = resources.get(b"Font") {
            if let Ok(font_map) = font_dict.as_dict() {
                for (name, _) in font_map.iter() {
                    if let Ok(name_str) = String::from_utf8(name.clone()) {
                        fonts.push(name_str);
                    }
                }
            }
        }
    }
    fonts
}

fn count_page_images(doc: &PdfDocument, page_id: ObjectId) -> usize {
    if let Ok((Some(resources), _)) = doc.get_page_resources(page_id) {
        if let Ok(xobject_dict) = resources.get(b"XObject") {
            if let Ok(xobject_map) = xobject_dict.as_dict() {
                let mut count = 0;
                for (_, obj_ref) in xobject_map.iter() {
                    if let Ok((_, obj)) = doc.dereference(obj_ref) {
                        if let Ok(dict) = obj.as_dict() {
                            if let Ok(subtype) = dict.get(b"Subtype") {
                                if let Ok(name) = subtype.as_name() {
                                    if name == b"Image" {
                                        count += 1;
                                    }
                                }
                            }
                        }
                    }
                }
                return count;
            }
        }
    }
    0
}

fn extract_metadata(doc: &PdfDocument) -> Metadata {
    let default_meta = Metadata {
        title: None,
        author: None,
        subject: None,
        keywords: None,
        creator: None,
        producer: None,
        creation_date: None,
        mod_date: None,
        pdf_version: doc.version.clone(),
    };
    match doc.trailer.get(b"Info") {
        Ok(info_ref) => match doc.dereference(info_ref) {
            Ok((_, Object::Dictionary(info_dict))) => Metadata {
                title: get_dict_string(info_dict, b"Title"),
                author: get_dict_string(info_dict, b"Author"),
                subject: get_dict_string(info_dict, b"Subject"),
                keywords: get_dict_string(info_dict, b"Keywords"),
                creator: get_dict_string(info_dict, b"Creator"),
                producer: get_dict_string(info_dict, b"Producer"),
                creation_date: extract_date_string(info_dict, b"CreationDate"),
                mod_date: extract_date_string(info_dict, b"ModDate"),
                pdf_version: doc.version.clone(),
            },
            _ => default_meta,
        },
        Err(_) => default_meta,
    }
}

fn count_objects(doc: &PdfDocument) -> ObjectSummary {
    let mut stream_count = 0;
    let mut font_count = 0;
    let mut image_count = 0;
    let mut page_count = 0;
    let mut catalog_count = 0;

    for obj in doc.objects.values() {
        match obj {
            Object::Stream(stream) => {
                stream_count += 1;
                let dict = &stream.dict;
                if let Ok(type_val) = dict.get(b"Type") {
                    if let Ok(name) = type_val.as_name() {
                        if name == b"Font" {
                            font_count += 1;
                        }
                    }
                }
                if let Ok(subtype) = dict.get(b"Subtype") {
                    if let Ok(sname) = subtype.as_name() {
                        if sname == b"Image" {
                            image_count += 1;
                        }
                    }
                }
            }
            Object::Dictionary(dict) => {
                if let Ok(type_val) = dict.get(b"Type") {
                    if let Ok(name) = type_val.as_name() {
                        match name {
                            b"Font" => font_count += 1,
                            b"Page" => page_count += 1,
                            b"Catalog" => catalog_count += 1,
                            _ => {}
                        }
                    }
                }
                if let Ok(subtype) = dict.get(b"Subtype") {
                    if let Ok(sname) = subtype.as_name() {
                        if sname == b"Image" {
                            image_count += 1;
                        }
                    }
                }
            }
            _ => {}
        }
    }

    let compressed = doc
        .objects
        .values()
        .filter(|obj| matches!(obj, Object::Stream(s) if s.dict.get(b"Filter").is_ok()))
        .count();

    ObjectSummary {
        total_objects: doc.objects.len(),
        stream_objects: stream_count,
        compressed_objects: compressed,
        font_objects: font_count,
        image_objects: image_count,
        page_objects: page_count,
        catalog_objects: catalog_count,
        xref_entries: doc.max_id as usize,
    }
}

fn get_font_details(doc: &PdfDocument, font_ref: &Object) -> (String, Option<String>, bool) {
    match doc.dereference(font_ref) {
        Ok((_, Object::Dictionary(dict))) => {
            let font_type = get_dict_string(dict, b"Subtype")
                .or_else(|| get_dict_string(dict, b"Type"))
                .unwrap_or_else(|| "Unknown".to_string());
            let encoding = get_dict_string(dict, b"Encoding");
            let embedded = dict.get(b"FontDescriptor").is_ok();
            (font_type, encoding, embedded)
        }
        _ => ("Unknown".to_string(), None, false),
    }
}

fn collect_fonts(doc: &PdfDocument, pages: &[PageInfo]) -> Vec<FontInfo> {
    use std::collections::HashMap;
    let mut font_map: HashMap<String, FontInfo> = HashMap::new();
    let page_map = doc.get_pages();
    for page in pages {
        let page_no = page.page_number;
        if let Some(&page_id) = page_map.get(&page_no) {
            if let Ok((Some(resources), _)) = doc.get_page_resources(page_id) {
                if let Ok(font_dict) = resources.get(b"Font") {
                    if let Ok(font_map_in_page) = font_dict.as_dict() {
                        for (name, font_ref) in font_map_in_page.iter() {
                            if let Ok(name_str) = String::from_utf8(name.clone()) {
                                let entry = font_map.entry(name_str.clone()).or_insert_with(|| {
                                    let (ft, enc, emb) = get_font_details(doc, font_ref);
                                    FontInfo {
                                        name: name_str,
                                        font_type: ft,
                                        encoding: enc,
                                        embedded: emb,
                                        pages_used: Vec::new(),
                                    }
                                });
                                if !entry.pages_used.contains(&page_no) {
                                    entry.pages_used.push(page_no);
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    font_map.into_values().collect()
}

fn collect_images(doc: &PdfDocument, pages: &[PageInfo]) -> Vec<ImageInfo> {
    let mut images = Vec::new();
    let page_map = doc.get_pages();
    for page in pages {
        let page_no = page.page_number;
        if let Some(&page_id) = page_map.get(&page_no) {
            if let Ok((Some(resources), _)) = doc.get_page_resources(page_id) {
                if let Ok(xobject_dict) = resources.get(b"XObject") {
                    if let Ok(xobject_map) = xobject_dict.as_dict() {
                        for (name, obj_ref) in xobject_map.iter() {
                            if let Ok(name_str) = String::from_utf8(name.clone()) {
                                if let Ok((_, obj)) = doc.dereference(obj_ref) {
                                    if let Ok(dict) = obj.as_dict() {
                                        if let Ok(subtype) = dict.get(b"Subtype") {
                                            if let Ok(sname) = subtype.as_name() {
                                                if sname == b"Image" {
                                                    let width = dict
                                                        .get(b"Width")
                                                        .ok()
                                                        .and_then(|o| o.as_i64().ok())
                                                        .map(|v| v as u32);
                                                    let height = dict
                                                        .get(b"Height")
                                                        .ok()
                                                        .and_then(|o| o.as_i64().ok())
                                                        .map(|v| v as u32);
                                                    let cs = get_dict_string(dict, b"ColorSpace");
                                                    let bpc = dict
                                                        .get(b"BitsPerComponent")
                                                        .ok()
                                                        .and_then(|o| o.as_i64().ok())
                                                        .map(|v| v as u32);
                                                    images.push(ImageInfo {
                                                        object_id: name_str,
                                                        width,
                                                        height,
                                                        color_space: cs,
                                                        bpc,
                                                        page_number: page_no,
                                                    });
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    images
}

pub fn parse_pdf(path: &Path) -> Result<Document> {
    let path_canonical = fs::canonicalize(path).map_err(PdfError::Io)?;
    let file_name = path_canonical
        .file_name()
        .and_then(|n| n.to_str())
        .map(|s| s.to_string())
        .unwrap_or_else(|| "unknown.pdf".to_string());
    let file_size = fs::metadata(&path_canonical).map_err(PdfError::Io)?.len();
    let doc = PdfDocument::load(&path_canonical).map_err(|e| PdfError::Parse {
        message: format!("Failed to load PDF: {}", e),
        detail: Some(format!("File: {}", file_name)),
    })?;
    let metadata = extract_metadata(&doc);
    let pages = extract_pages(&doc)?;
    let fonts = collect_fonts(&doc, &pages);
    let images = collect_images(&doc, &pages);
    let object_summary = count_objects(&doc);
    Ok(Document {
        path: path_canonical,
        file_name,
        file_size,
        metadata,
        pages,
        fonts,
        images,
        object_summary,
    })
}

pub fn is_pdf(path: &Path) -> bool {
    use std::io::Read;
    if let Ok(mut file) = fs::File::open(path) {
        let mut header = [0u8; 8];
        if file.read_exact(&mut header).is_ok() {
            return header.starts_with(b"%PDF-");
        }
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn test_decode_pdf_string() {
        assert_eq!(super::decode_pdf_string("hello"), "hello");
    }
    #[test]
    fn test_is_pdf_nonexistent() {
        assert!(!is_pdf(Path::new("nonexistent_file_xyz.pdf")));
    }
}
