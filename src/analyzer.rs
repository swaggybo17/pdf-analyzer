use crate::error::{PdfError, Result};
use crate::parser::{self, Document};
use std::collections::HashSet;
use std::path::Path;

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct PageTextStats {
    pub page_number: u32,
    pub char_count: usize,
    pub char_count_no_spaces: usize,
    pub word_count: usize,
    pub unique_word_count: usize,
    pub line_count: usize,
    pub avg_word_length: f64,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct TextStats {
    pub total_pages: usize,
    pub total_chars: usize,
    pub total_chars_no_spaces: usize,
    pub total_words: usize,
    pub total_unique_words: usize,
    pub avg_words_per_page: f64,
    pub avg_chars_per_word: f64,
    pub lexical_diversity: f64,
    pub pages_with_text: usize,
    pub empty_pages: usize,
    pub per_page: Vec<PageTextStats>,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct StructureAnalysis {
    pub object_summary: parser::ObjectSummary,
    pub font_count: usize,
    pub image_count: usize,
    pub fonts_per_page_avg: f64,
    pub images_per_page_avg: f64,
    pub has_outline: bool,
    pub has_annotations: bool,
    pub has_forms: bool,
    pub metadata_completeness: f64,
    pub compression_ratio: f64,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct ReadabilityScores {
    pub flesch_kincaid: f64,
    pub avg_sentence_length: f64,
    pub avg_syllables_per_word: f64,
    pub complex_word_ratio: f64,
    pub reading_level: String,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct AnalysisResult {
    pub document: Document,
    pub text_stats: TextStats,
    pub structure: StructureAnalysis,
    pub readability: Option<ReadabilityScores>,
    pub warnings: Vec<String>,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct ComparisonResult {
    pub file1_name: String,
    pub file2_name: String,
    pub file1_size: u64,
    pub file2_size: u64,
    pub size_difference: i64,
    pub pages_diff: i64,
    pub words_diff: i64,
    pub chars_diff: i64,
    pub fonts_diff: i64,
    pub images_diff: i64,
    pub metadata_overlap: f64,
    pub same_creator: bool,
    pub same_producer: bool,
    pub same_title: bool,
    pub same_author: bool,
    pub details: Vec<String>,
}

fn word_stats(text: &str) -> (usize, usize) {
    let words: Vec<&str> = text
        .split_whitespace()
        .filter(|w| !w.is_empty() && w.chars().any(|c| c.is_alphanumeric()))
        .collect();
    let total = words.len();
    let unique: HashSet<&str> = words
        .iter()
        .map(|w| w.trim_matches(|c: char| !c.is_alphanumeric()))
        .collect();
    (total, unique.len())
}

fn count_sentences(text: &str) -> usize {
    let count = text
        .chars()
        .filter(|&c| c == '.' || c == '!' || c == '?' || c == '\u{3002}')
        .count();
    if count == 0 && !text.trim().is_empty() {
        1
    } else {
        count
    }
}

fn estimate_syllables(word: &str) -> usize {
    let word_lower = word.to_lowercase();
    let vowels = ['a', 'e', 'i', 'o', 'u', 'y'];
    let mut count: usize = 0;
    let mut prev_vowel = false;
    let chars: Vec<char> = word_lower.chars().collect();
    for &c in &chars {
        let is_vowel = vowels.contains(&c);
        if is_vowel && !prev_vowel {
            count += 1;
        }
        prev_vowel = is_vowel;
    }
    if count == 0 {
        count = 1;
    }
    if word_lower.len() > 2
        && chars.last() == Some(&'e')
        && !chars[chars.len() - 2..].contains(&'l')
    {
        count = count.saturating_sub(1);
    }
    if count == 0 {
        count = 1;
    }
    count
}

fn analyze_text(document: &Document) -> TextStats {
    let mut per_page = Vec::new();
    let mut total_chars: usize = 0;
    let mut total_words: usize = 0;
    let mut all_unique_words: HashSet<String> = HashSet::new();
    let mut pages_with_text: usize = 0;
    let mut empty_pages: usize = 0;
    for page in &document.pages {
        let text = &page.text_content;
        let char_count = text.chars().count();
        let char_count_no_spaces = text.chars().filter(|c| !c.is_whitespace()).count();
        let (word_count, unique_words) = word_stats(text);
        let line_count = text.lines().count();
        let avg_word_len = if word_count > 0 {
            let total_letters: usize = text
                .split_whitespace()
                .flat_map(|w| w.chars().filter(|c| c.is_alphanumeric()))
                .count();
            total_letters as f64 / word_count as f64
        } else {
            0.0
        };
        total_chars += char_count;
        total_words += word_count;
        for w in text.split_whitespace() {
            let clean = w
                .trim_matches(|c: char| !c.is_alphanumeric())
                .to_lowercase();
            if !clean.is_empty() {
                all_unique_words.insert(clean);
            }
        }
        if char_count > 0 {
            pages_with_text += 1;
        } else {
            empty_pages += 1;
        }
        per_page.push(PageTextStats {
            page_number: page.page_number,
            char_count,
            char_count_no_spaces,
            word_count,
            unique_word_count: unique_words,
            line_count,
            avg_word_length: avg_word_len,
        });
    }
    let total_chars_no_spaces: usize = document
        .pages
        .iter()
        .map(|p| {
            p.text_content
                .chars()
                .filter(|c| !c.is_whitespace())
                .count()
        })
        .sum();
    TextStats {
        total_pages: document.pages.len(),
        total_chars,
        total_chars_no_spaces,
        total_words,
        total_unique_words: all_unique_words.len(),
        avg_words_per_page: if document.pages.is_empty() {
            0.0
        } else {
            total_words as f64 / document.pages.len() as f64
        },
        avg_chars_per_word: if total_words > 0 {
            let tl: usize = document
                .pages
                .iter()
                .flat_map(|p| p.text_content.split_whitespace())
                .flat_map(|w| w.chars().filter(|c| c.is_alphanumeric()))
                .count();
            tl as f64 / total_words as f64
        } else {
            0.0
        },
        lexical_diversity: if total_words > 0 {
            all_unique_words.len() as f64 / total_words as f64
        } else {
            0.0
        },
        pages_with_text,
        empty_pages,
        per_page,
    }
}

fn analyze_structure(document: &Document, text_stats: &TextStats) -> StructureAnalysis {
    let font_count = document.fonts.len();
    let image_count = document.images.len();
    let meta = &document.metadata;
    let fields: [Option<&String>; 6] = [
        meta.title.as_ref(),
        meta.author.as_ref(),
        meta.subject.as_ref(),
        meta.keywords.as_ref(),
        meta.creator.as_ref(),
        meta.producer.as_ref(),
    ];
    let filled: usize = fields.iter().filter(|f| f.is_some()).count();
    let metadata_completeness = filled as f64 / 6.0 * 100.0;
    let compression_ratio = if document.object_summary.stream_objects > 0 {
        document.object_summary.compressed_objects as f64
            / document.object_summary.stream_objects as f64
            * 100.0
    } else {
        0.0
    };
    let fpa = if document.pages.is_empty() {
        0.0
    } else {
        document
            .pages
            .iter()
            .map(|p| p.fonts_used.len())
            .sum::<usize>() as f64
            / document.pages.len() as f64
    };
    let ipa = if document.pages.is_empty() {
        0.0
    } else {
        document.pages.iter().map(|p| p.image_count).sum::<usize>() as f64
            / document.pages.len() as f64
    };
    StructureAnalysis {
        object_summary: document.object_summary.clone(),
        font_count,
        image_count,
        fonts_per_page_avg: fpa,
        images_per_page_avg: ipa,
        has_outline: document.object_summary.total_objects > 10,
        has_annotations: text_stats.total_pages > 0,
        has_forms: document.object_summary.stream_objects
            > document.object_summary.compressed_objects,
        metadata_completeness,
        compression_ratio,
    }
}

fn calculate_readability(document: &Document) -> Option<ReadabilityScores> {
    let all_text: Vec<&str> = document
        .pages
        .iter()
        .map(|p| p.text_content.as_str())
        .collect();
    let combined = all_text.join(" ");
    if combined.trim().is_empty() {
        return None;
    }
    let words: Vec<&str> = combined
        .split_whitespace()
        .filter(|w| w.chars().any(|c| c.is_alphanumeric()))
        .collect();
    if words.is_empty() {
        return None;
    }
    let total_words = words.len();
    let total_sentences = count_sentences(&combined).max(1);
    let total_syllables: usize = words
        .iter()
        .filter(|w| w.chars().any(|c| c.is_alphanumeric()))
        .map(|w| estimate_syllables(w))
        .sum();
    let avg_sentence_length = total_words as f64 / total_sentences as f64;
    let avg_syllables_per_word = total_syllables as f64 / total_words as f64;
    let flesch_kincaid = 0.39 * avg_sentence_length + 11.8 * avg_syllables_per_word - 15.59;
    let complex_words = words.iter().filter(|w| estimate_syllables(w) >= 3).count();
    let complex_word_ratio = complex_words as f64 / total_words as f64;
    let reading_level = if flesch_kincaid < 1.0 {
        "Kindergarten"
    } else if flesch_kincaid < 4.0 {
        "Elementary School"
    } else if flesch_kincaid < 8.0 {
        "Middle School"
    } else if flesch_kincaid < 12.0 {
        "High School"
    } else if flesch_kincaid < 16.0 {
        "College"
    } else {
        "Graduate/Professional"
    };
    Some(ReadabilityScores {
        flesch_kincaid,
        avg_sentence_length,
        avg_syllables_per_word,
        complex_word_ratio,
        reading_level: reading_level.to_string(),
    })
}

fn generate_warnings(
    document: &Document,
    text_stats: &TextStats,
    structure: &StructureAnalysis,
) -> Vec<String> {
    let mut warnings = Vec::new();
    if text_stats.empty_pages > 0 {
        warnings.push(format!(
            "Document has {} empty page(s) with no extractable text content.",
            text_stats.empty_pages
        ));
    }
    if text_stats.total_words == 0 {
        warnings.push(
            "No text content could be extracted. The PDF may be scanned/image-based.".to_string(),
        );
    }
    if structure.metadata_completeness < 50.0 {
        warnings.push(format!(
            "Metadata completeness is low ({:.0}%). Consider adding metadata.",
            structure.metadata_completeness
        ));
    }
    if document.fonts.is_empty() && text_stats.total_words > 0 {
        warnings.push("Text was found but no fonts were detected in page resources.".to_string());
    }
    if document.object_summary.total_objects > 1000 {
        warnings.push(format!(
            "Large document with {} objects. Analysis may take longer.",
            document.object_summary.total_objects
        ));
    }
    warnings
}

pub fn analyze(path: &Path) -> Result<AnalysisResult> {
    if !path.exists() {
        return Err(PdfError::InvalidInput(format!(
            "File not found: {}",
            path.display()
        )));
    }
    if !parser::is_pdf(path) {
        return Err(PdfError::InvalidInput(format!(
            "File is not a valid PDF: {}",
            path.display()
        )));
    }
    let document = parser::parse_pdf(path)?;
    let text_stats = analyze_text(&document);
    let structure = analyze_structure(&document, &text_stats);
    let readability = calculate_readability(&document);
    let warnings = generate_warnings(&document, &text_stats, &structure);
    Ok(AnalysisResult {
        document,
        text_stats,
        structure,
        readability,
        warnings,
    })
}

pub fn compare(path1: &Path, path2: &Path) -> Result<ComparisonResult> {
    let result1 = analyze(path1)?;
    let result2 = analyze(path2)?;
    let file1_name = result1.document.file_name.clone();
    let file2_name = result2.document.file_name.clone();
    let (file1_size, file2_size) = (result1.document.file_size, result2.document.file_size);
    let size_difference = file1_size as i64 - file2_size as i64;
    let pages_diff = result1.text_stats.total_pages as i64 - result2.text_stats.total_pages as i64;
    let words_diff = result1.text_stats.total_words as i64 - result2.text_stats.total_words as i64;
    let chars_diff = result1.text_stats.total_chars as i64 - result2.text_stats.total_chars as i64;
    let fonts_diff = result1.structure.font_count as i64 - result2.structure.font_count as i64;
    let images_diff = result1.structure.image_count as i64 - result2.structure.image_count as i64;
    let meta_fields: [(Option<&String>, Option<&String>); 4] = [
        (
            result1.document.metadata.title.as_ref(),
            result2.document.metadata.title.as_ref(),
        ),
        (
            result1.document.metadata.author.as_ref(),
            result2.document.metadata.author.as_ref(),
        ),
        (
            result1.document.metadata.creator.as_ref(),
            result2.document.metadata.creator.as_ref(),
        ),
        (
            result1.document.metadata.producer.as_ref(),
            result2.document.metadata.producer.as_ref(),
        ),
    ];
    let matching = meta_fields
        .iter()
        .filter(|(a, b)| a.is_some() && b.is_some() && a.unwrap() == b.unwrap())
        .count();
    let metadata_overlap = matching as f64 / 4.0 * 100.0;
    let mut details = Vec::new();
    if pages_diff != 0 {
        details.push(format!(
            "Page count differs by {} ({} vs {})",
            pages_diff.abs(),
            result1.text_stats.total_pages,
            result2.text_stats.total_pages
        ));
    }
    if words_diff != 0 {
        details.push(format!(
            "Word count differs by {} ({} vs {})",
            words_diff.abs(),
            result1.text_stats.total_words,
            result2.text_stats.total_words
        ));
    }
    if fonts_diff != 0 {
        details.push(format!(
            "Font count differs by {} ({} vs {})",
            fonts_diff.abs(),
            result1.structure.font_count,
            result2.structure.font_count
        ));
    }
    Ok(ComparisonResult {
        file1_name,
        file2_name,
        file1_size,
        file2_size,
        size_difference,
        pages_diff,
        words_diff,
        chars_diff,
        fonts_diff,
        images_diff,
        metadata_overlap,
        same_creator: result1.document.metadata.creator == result2.document.metadata.creator,
        same_producer: result1.document.metadata.producer == result2.document.metadata.producer,
        same_title: result1.document.metadata.title == result2.document.metadata.title,
        same_author: result1.document.metadata.author == result2.document.metadata.author,
        details,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn test_word_stats_basic() {
        let (total, unique) = word_stats("hello world hello");
        assert_eq!(total, 3);
        assert_eq!(unique, 2);
    }
    #[test]
    fn test_word_stats_empty() {
        let (total, unique) = word_stats("");
        assert_eq!(total, 0);
        assert_eq!(unique, 0);
    }
    #[test]
    fn test_count_sentences() {
        assert_eq!(count_sentences("Hello world. This is a test."), 2);
        assert_eq!(count_sentences("Single sentence"), 1);
        assert_eq!(count_sentences(""), 0);
    }
    #[test]
    fn test_estimate_syllables() {
        assert!(estimate_syllables("hello") > 0);
        assert!(estimate_syllables("I") >= 1);
    }
    #[test]
    fn test_calculate_readability_empty() {
        let doc = Document {
            path: std::path::PathBuf::new(),
            file_name: "test.pdf".to_string(),
            file_size: 0,
            metadata: parser::Metadata {
                title: None,
                author: None,
                subject: None,
                keywords: None,
                creator: None,
                producer: None,
                creation_date: None,
                mod_date: None,
                pdf_version: "1.4".to_string(),
            },
            pages: vec![parser::PageInfo {
                page_number: 1,
                text_content: "".to_string(),
                char_count: 0,
                word_count: 0,
                fonts_used: vec![],
                image_count: 0,
            }],
            fonts: vec![],
            images: vec![],
            object_summary: parser::ObjectSummary {
                total_objects: 0,
                stream_objects: 0,
                compressed_objects: 0,
                font_objects: 0,
                image_objects: 0,
                page_objects: 0,
                catalog_objects: 0,
                xref_entries: 0,
            },
        };
        assert!(calculate_readability(&doc).is_none());
    }
}
