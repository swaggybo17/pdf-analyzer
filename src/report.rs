use crate::analyzer::{AnalysisResult, ComparisonResult};
use crate::error::{PdfError, Result};
use std::fs;
use std::path::Path;

/// Supported report output formats.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ReportFormat {
    Text,
    Markdown,
    Json,
}

impl ReportFormat {
    /// Parse a format string to ReportFormat.
    pub fn from_str(s: &str) -> Option<Self> {
        match s.to_lowercase().as_str() {
            "text" | "txt" => Some(ReportFormat::Text),
            "markdown" | "md" => Some(ReportFormat::Markdown),
            "json" => Some(ReportFormat::Json),
            _ => None,
        }
    }

    /// Get the file extension for this format.
    #[allow(dead_code)]
    pub fn extension(&self) -> &'static str {
        match self {
            ReportFormat::Text => "txt",
            ReportFormat::Markdown => "md",
            ReportFormat::Json => "json",
        }
    }
}

/// Generate a report string from an analysis result.
pub fn generate_report(result: &AnalysisResult, format: ReportFormat) -> Result<String> {
    match format {
        ReportFormat::Text => generate_text_report(result),
        ReportFormat::Markdown => generate_markdown_report(result),
        ReportFormat::Json => generate_json_report(result),
    }
}

/// Generate a comparison report string.
pub fn generate_comparison_report(
    result: &ComparisonResult,
    format: ReportFormat,
) -> Result<String> {
    match format {
        ReportFormat::Text => generate_text_comparison(result),
        ReportFormat::Markdown => generate_markdown_comparison(result),
        ReportFormat::Json => generate_json_comparison(result),
    }
}

/// Export a report to a file.
pub fn export_report(result: &AnalysisResult, path: &Path, format: ReportFormat) -> Result<()> {
    let report = generate_report(result, format)?;
    fs::write(path, report).map_err(|e| PdfError::Report {
        message: format!("Failed to write report to {}", path.display()),
        detail: Some(e.to_string()),
    })
}

/// Export a comparison report to a file.
pub fn export_comparison_report(
    result: &ComparisonResult,
    path: &Path,
    format: ReportFormat,
) -> Result<()> {
    let report = generate_comparison_report(result, format)?;
    fs::write(path, report).map_err(|e| PdfError::Report {
        message: format!("Failed to write comparison report to {}", path.display()),
        detail: Some(e.to_string()),
    })
}

// ─── Text Report ────────────────────────────────────────────────────────────

/// Generate a plain text report.
fn generate_text_report(result: &AnalysisResult) -> Result<String> {
    let mut output = String::new();

    // Header
    output.push_str(&format!(
        "PDF Analysis Report\n\
         ====================\n\
         File: {}\n\
         Size: {} bytes\n\
         PDF Version: {}\n\n",
        result.document.file_name, result.document.file_size, result.document.metadata.pdf_version
    ));

    // Metadata section
    output.push_str("Metadata\n--------\n");
    let meta = &result.document.metadata;
    output.push_str(&format!(
        "  Title:    {}\n\
         Author:   {}\n\
         Subject:  {}\n\
         Keywords: {}\n\
         Creator:  {}\n\
         Producer: {}\n\
         Created:  {}\n\
         Modified: {}\n\n",
        meta.title.as_deref().unwrap_or("(not set)"),
        meta.author.as_deref().unwrap_or("(not set)"),
        meta.subject.as_deref().unwrap_or("(not set)"),
        meta.keywords.as_deref().unwrap_or("(not set)"),
        meta.creator.as_deref().unwrap_or("(not set)"),
        meta.producer.as_deref().unwrap_or("(not set)"),
        meta.creation_date.as_deref().unwrap_or("(not set)"),
        meta.mod_date.as_deref().unwrap_or("(not set)"),
    ));

    // Text Statistics section
    output.push_str(&format!(
        "Text Statistics\n---------------\n\
         Total Pages:     {}\n\
         Pages with Text: {}\n\
         Empty Pages:     {}\n\
         Total Words:     {}\n\
         Total Chars:     {} ({} without spaces)\n\
         Unique Words:    {}\n\
         Avg Words/Page:  {:.1}\n\
         Avg Chars/Word:  {:.2}\n\
         Lexical Diversity: {:.2}\n\n",
        result.text_stats.total_pages,
        result.text_stats.pages_with_text,
        result.text_stats.empty_pages,
        result.text_stats.total_words,
        result.text_stats.total_chars,
        result.text_stats.total_chars_no_spaces,
        result.text_stats.total_unique_words,
        result.text_stats.avg_words_per_page,
        result.text_stats.avg_chars_per_word,
        result.text_stats.lexical_diversity,
    ));

    // Structure section
    let s = &result.structure;
    output.push_str(&format!(
        "Structure Analysis\n-----------------\n\
         Total Objects:     {}\n\
         Stream Objects:    {}\n\
         Compressed Objs:   {}\n\
         Font Objects:      {}\n\
         Image Objects:     {}\n\
         Page Objects:      {}\n\
         Catalog Objects:   {}\n\
         Unique Fonts:      {}\n\
         Unique Images:     {}\n\
         Metadata Completeness: {:.0}%\n\
         Compression Ratio:     {:.1}%\n\n",
        s.object_summary.total_objects,
        s.object_summary.stream_objects,
        s.object_summary.compressed_objects,
        s.object_summary.font_objects,
        s.object_summary.image_objects,
        s.object_summary.page_objects,
        s.object_summary.catalog_objects,
        s.font_count,
        s.image_count,
        s.metadata_completeness,
        s.compression_ratio,
    ));

    // Per-page breakdown
    output.push_str("Per-Page Breakdown\n-----------------\n");
    for page in &result.text_stats.per_page {
        output.push_str(&format!(
            "  Page {}: {} chars, {} words, {} fonts, {} images\n",
            page.page_number,
            page.char_count,
            page.word_count,
            result.document.pages[(page.page_number - 1) as usize]
                .fonts_used
                .len(),
            result.document.pages[(page.page_number - 1) as usize].image_count,
        ));
    }
    output.push('\n');

    // Font details
    if !result.document.fonts.is_empty() {
        output.push_str("Font Details\n------------\n");
        for font in &result.document.fonts {
            let embedded = if font.embedded { "yes" } else { "no" };
            let enc = font.encoding.as_deref().unwrap_or("default");
            let pages: Vec<String> = font.pages_used.iter().map(|p| p.to_string()).collect();
            output.push_str(&format!(
                "  - {} (Type: {}, Encoding: {}, Embedded: {}, Pages: {})\n",
                font.name,
                font.font_type,
                enc,
                embedded,
                pages.join(", "),
            ));
        }
        output.push('\n');
    }

    // Readability
    if let Some(r) = &result.readability {
        output.push_str(&format!(
            "Readability Analysis\n-------------------\n\
             Flesch-Kincaid Grade:  {:.1}\n\
             Reading Level:         {}\n\
             Avg Sentence Length:   {:.1} words\n\
             Avg Syllables/Word:    {:.2}\n\
             Complex Word Ratio:    {:.1}%\n\n",
            r.flesch_kincaid,
            r.reading_level,
            r.avg_sentence_length,
            r.avg_syllables_per_word,
            r.complex_word_ratio * 100.0,
        ));
    }

    // Warnings
    if !result.warnings.is_empty() {
        output.push_str("Warnings\n--------\n");
        for (i, warning) in result.warnings.iter().enumerate() {
            output.push_str(&format!("  {}. {}\n", i + 1, warning));
        }
        output.push('\n');
    }

    output.push_str("--- End of Report ---\n");
    Ok(output)
}

/// Generate a plain text comparison report.
fn generate_text_comparison(result: &ComparisonResult) -> Result<String> {
    let mut output = String::new();
    output.push_str(&format!(
        "PDF Comparison Report\n\
         ======================\n\n\
         File 1: {}\n\
         File 2: {}\n\n\
         --- Comparison Results ---\n\n\
         Size:         {} bytes vs {} bytes (diff: {})\n\
         Pages:        {} vs {} (diff: {})\n\
         Words:        {} vs {} (diff: {})\n\
         Characters:   {} vs {} (diff: {})\n\
         Fonts:        {} vs {} (diff: {})\n\
         Images:       {} vs {} (diff: {})\n\n\
         Metadata Overlap: {:.0}%\n\
         Same Creator:    {}\n\
         Same Producer:   {}\n\
         Same Title:      {}\n\
         Same Author:     {}\n\n",
        result.file1_name,
        result.file2_name,
        result.file1_size,
        result.file2_size,
        result.size_difference,
        result.file1_size,
        result.file2_size,
        result.pages_diff,
        result.file1_size,
        result.file2_size,
        result.words_diff,
        result.file1_size,
        result.file2_size,
        result.chars_diff,
        result.file1_size,
        result.file2_size,
        result.fonts_diff,
        result.file1_size,
        result.file2_size,
        result.images_diff,
        result.metadata_overlap,
        if result.same_creator { "yes" } else { "no" },
        if result.same_producer { "yes" } else { "no" },
        if result.same_title { "yes" } else { "no" },
        if result.same_author { "yes" } else { "no" },
    ));

    if !result.details.is_empty() {
        output.push_str("Key Differences:\n");
        for detail in &result.details {
            output.push_str(&format!("  - {}\n", detail));
        }
    }

    Ok(output)
}

// ─── Markdown Report ───────────────────────────────────────────────────────

/// Generate a Markdown report.
fn generate_markdown_report(result: &AnalysisResult) -> Result<String> {
    let mut md = String::new();

    md.push_str("# PDF Analysis Report\n\n");

    // File info
    md.push_str(&format!(
        "## File Information\n\n\
         | Property | Value |\n\
         |----------|-------|\n\
         | File Name | {} |\n\
         | File Size | {} bytes |\n\
         | PDF Version | {} |\n\n",
        result.document.file_name, result.document.file_size, result.document.metadata.pdf_version,
    ));

    // Metadata
    let meta = &result.document.metadata;
    md.push_str("## Metadata\n\n| Field | Value |\n|-------|-------|\n");
    md.push_str(&format!(
        "| Title | {} |\n\
         | Author | {} |\n\
         | Subject | {} |\n\
         | Keywords | {} |\n\
         | Creator | {} |\n\
         | Producer | {} |\n\
         | Created | {} |\n\
         | Modified | {} |\n\n",
        meta.title.as_deref().unwrap_or("*(not set)*"),
        meta.author.as_deref().unwrap_or("*(not set)*"),
        meta.subject.as_deref().unwrap_or("*(not set)*"),
        meta.keywords.as_deref().unwrap_or("*(not set)*"),
        meta.creator.as_deref().unwrap_or("*(not set)*"),
        meta.producer.as_deref().unwrap_or("*(not set)*"),
        meta.creation_date.as_deref().unwrap_or("*(not set)*"),
        meta.mod_date.as_deref().unwrap_or("*(not set)*"),
    ));

    // Text Statistics
    md.push_str(&format!(
        "## Text Statistics\n\n\
         | Metric | Value |\n\
         |--------|-------|\n\
         | Total Pages | {} |\n\
         | Pages with Text | {} |\n\
         | Empty Pages | {} |\n\
         | Total Words | {} |\n\
         | Total Characters | {} |\n\
         | Characters (no spaces) | {} |\n\
         | Unique Words | {} |\n\
         | Avg Words/Page | {:.1} |\n\
         | Avg Chars/Word | {:.2} |\n\
         | Lexical Diversity | {:.2} |\n\n",
        result.text_stats.total_pages,
        result.text_stats.pages_with_text,
        result.text_stats.empty_pages,
        result.text_stats.total_words,
        result.text_stats.total_chars,
        result.text_stats.total_chars_no_spaces,
        result.text_stats.total_unique_words,
        result.text_stats.avg_words_per_page,
        result.text_stats.avg_chars_per_word,
        result.text_stats.lexical_diversity,
    ));

    // Structure
    let s = &result.structure;
    md.push_str(&format!(
        "## Structure Analysis\n\n\
         | Metric | Value |\n\
         |--------|-------|\n\
         | Total Objects | {} |\n\
         | Stream Objects | {} |\n\
         | Compressed Objects | {} |\n\
         | Font Objects | {} |\n\
         | Image Objects | {} |\n\
         | Unique Fonts | {} |\n\
         | Unique Images | {} |\n\
         | Metadata Completeness | {:.0}% |\n\
         | Compression Ratio | {:.1}% |\n\n",
        s.object_summary.total_objects,
        s.object_summary.stream_objects,
        s.object_summary.compressed_objects,
        s.object_summary.font_objects,
        s.object_summary.image_objects,
        s.font_count,
        s.image_count,
        s.metadata_completeness,
        s.compression_ratio,
    ));

    // Per-page table
    md.push_str(
        "## Per-Page Breakdown\n\n\
         | Page | Chars | Words | Fonts | Images |\n\
         |------|-------|-------|-------|--------|\n",
    );
    for page in &result.text_stats.per_page {
        md.push_str(&format!(
            "| {} | {} | {} | {} | {} |\n",
            page.page_number,
            page.char_count,
            page.word_count,
            result.document.pages[(page.page_number - 1) as usize]
                .fonts_used
                .len(),
            result.document.pages[(page.page_number - 1) as usize].image_count,
        ));
    }
    md.push('\n');

    // Font details
    if !result.document.fonts.is_empty() {
        md.push_str(
            "## Font Details\n\n\
             | Name | Type | Encoding | Embedded | Pages |\n\
             |------|------|----------|----------|-------|\n",
        );
        for font in &result.document.fonts {
            let embedded = if font.embedded { "Yes" } else { "No" };
            let enc = font.encoding.as_deref().unwrap_or("Default");
            let pages: Vec<String> = font.pages_used.iter().map(|p| p.to_string()).collect();
            md.push_str(&format!(
                "| {} | {} | {} | {} | {} |\n",
                font.name,
                font.font_type,
                enc,
                embedded,
                pages.join(", "),
            ));
        }
        md.push('\n');
    }

    // Readability
    if let Some(r) = &result.readability {
        md.push_str(&format!(
            "## Readability Analysis\n\n\
             | Metric | Value |\n\
             |--------|-------|\n\
             | Flesch-Kincaid Grade | {:.1} |\n\
             | Reading Level | {} |\n\
             | Avg Sentence Length | {:.1} words |\n\
             | Avg Syllables/Word | {:.2} |\n\
             | Complex Word Ratio | {:.1}% |\n\n",
            r.flesch_kincaid,
            r.reading_level,
            r.avg_sentence_length,
            r.avg_syllables_per_word,
            r.complex_word_ratio * 100.0,
        ));
    }

    // Warnings
    if !result.warnings.is_empty() {
        md.push_str("## Warnings\n\n");
        for warning in &result.warnings {
            md.push_str(&format!("- {}\n", warning));
        }
        md.push('\n');
    }

    Ok(md)
}

/// Generate a Markdown comparison report.
fn generate_markdown_comparison(result: &ComparisonResult) -> Result<String> {
    let mut md = String::new();
    md.push_str("# PDF Comparison Report\n\n");

    md.push_str("## Files\n\n| | File 1 | File 2 |\n|---|---|----|\n");

    let yes_no = |b: bool| if b { "Yes" } else { "No" };

    md.push_str(&format!(
        "| Name | {} | {} |\n\
         | Size | {} bytes | {} bytes |\n\
         | Pages | {} | {} |\n\n",
        result.file1_name,
        result.file2_name,
        result.file1_size,
        result.file2_size,
        result.file1_size,
        result.file2_size,
    ));

    md.push_str(
        "## Comparison\n\n\
         | Metric | Difference |\n\
         |--------|-----------|\n",
    );
    md.push_str(&format!(
        "| Size | {} |\n\
         | Pages | {} |\n\
         | Words | {} |\n\
         | Characters | {} |\n\
         | Fonts | {} |\n\
         | Images | {} |\n\n",
        result.size_difference,
        result.pages_diff,
        result.words_diff,
        result.chars_diff,
        result.fonts_diff,
        result.images_diff,
    ));

    md.push_str(&format!(
        "## Metadata Comparison\n\n\
         | Property | Match |\n\
         |----------|-------|\n\
         | Creator | {} |\n\
         | Producer | {} |\n\
         | Title | {} |\n\
         | Author | {} |\n\
         | Overall Overlap | {:.0}% |\n\n",
        yes_no(result.same_creator),
        yes_no(result.same_producer),
        yes_no(result.same_title),
        yes_no(result.same_author),
        result.metadata_overlap,
    ));

    if !result.details.is_empty() {
        md.push_str("## Key Differences\n\n");
        for detail in &result.details {
            md.push_str(&format!("- {}\n", detail));
        }
        md.push('\n');
    }

    Ok(md)
}

// ─── JSON Report ───────────────────────────────────────────────────────────

/// Generate a JSON report.
fn generate_json_report(result: &AnalysisResult) -> Result<String> {
    serde_json::to_string_pretty(result).map_err(|e| PdfError::Report {
        message: "Failed to serialize analysis to JSON".to_string(),
        detail: Some(e.to_string()),
    })
}

/// Generate a JSON comparison report.
fn generate_json_comparison(result: &ComparisonResult) -> Result<String> {
    serde_json::to_string_pretty(result).map_err(|e| PdfError::Report {
        message: "Failed to serialize comparison to JSON".to_string(),
        detail: Some(e.to_string()),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::parser::{self, Document, PageInfo};

    fn create_sample_analysis() -> AnalysisResult {
        AnalysisResult {
            document: Document {
                path: std::path::PathBuf::from("test.pdf"),
                file_name: "test.pdf".to_string(),
                file_size: 12345,
                metadata: parser::Metadata {
                    title: Some("Test Document".to_string()),
                    author: Some("Test Author".to_string()),
                    subject: None,
                    keywords: None,
                    creator: Some("Test Creator".to_string()),
                    producer: Some("Test Producer".to_string()),
                    creation_date: None,
                    mod_date: None,
                    pdf_version: "1.7".to_string(),
                },
                pages: vec![PageInfo {
                    page_number: 1,
                    text_content: "Hello world. This is a test document.".to_string(),
                    char_count: 38,
                    word_count: 7,
                    fonts_used: vec!["F1".to_string()],
                    image_count: 0,
                }],
                fonts: vec![parser::FontInfo {
                    name: "F1".to_string(),
                    font_type: "Type1".to_string(),
                    encoding: Some("WinAnsiEncoding".to_string()),
                    embedded: true,
                    pages_used: vec![1],
                }],
                images: vec![],
                object_summary: parser::ObjectSummary {
                    total_objects: 15,
                    stream_objects: 3,
                    compressed_objects: 2,
                    font_objects: 1,
                    image_objects: 0,
                    page_objects: 1,
                    catalog_objects: 1,
                    xref_entries: 15,
                },
            },
            text_stats: crate::analyzer::TextStats {
                total_pages: 1,
                total_chars: 38,
                total_chars_no_spaces: 31,
                total_words: 7,
                total_unique_words: 7,
                avg_words_per_page: 7.0,
                avg_chars_per_word: 4.43,
                lexical_diversity: 1.0,
                pages_with_text: 1,
                empty_pages: 0,
                per_page: vec![],
            },
            structure: crate::analyzer::StructureAnalysis {
                object_summary: parser::ObjectSummary {
                    total_objects: 15,
                    stream_objects: 3,
                    compressed_objects: 2,
                    font_objects: 1,
                    image_objects: 0,
                    page_objects: 1,
                    catalog_objects: 1,
                    xref_entries: 15,
                },
                font_count: 1,
                image_count: 0,
                fonts_per_page_avg: 1.0,
                images_per_page_avg: 0.0,
                has_outline: true,
                has_annotations: true,
                has_forms: false,
                metadata_completeness: 50.0,
                compression_ratio: 66.7,
            },
            readability: Some(crate::analyzer::ReadabilityScores {
                flesch_kincaid: 5.2,
                avg_sentence_length: 7.0,
                avg_syllables_per_word: 1.4,
                complex_word_ratio: 0.1,
                reading_level: "Middle School".to_string(),
            }),
            warnings: vec![],
        }
    }

    #[test]
    fn test_report_format_from_str() {
        assert_eq!(ReportFormat::from_str("text"), Some(ReportFormat::Text));
        assert_eq!(
            ReportFormat::from_str("markdown"),
            Some(ReportFormat::Markdown)
        );
        assert_eq!(ReportFormat::from_str("json"), Some(ReportFormat::Json));
        assert_eq!(ReportFormat::from_str("unknown"), None);
    }

    #[test]
    fn test_generate_text_report() {
        let analysis = create_sample_analysis();
        let report = generate_text_report(&analysis).unwrap();
        assert!(report.contains("PDF Analysis Report"));
        assert!(report.contains("test.pdf"));
        assert!(report.contains("Test Document"));
        assert!(report.contains("Total Words:     7"));
    }

    #[test]
    fn test_generate_markdown_report() {
        let analysis = create_sample_analysis();
        let report = generate_markdown_report(&analysis).unwrap();
        assert!(report.contains("# PDF Analysis Report"));
        assert!(report.contains("| File Name | test.pdf |"));
    }

    #[test]
    fn test_generate_json_report() {
        let analysis = create_sample_analysis();
        let report = generate_json_report(&analysis).unwrap();
        assert!(report.contains("\"file_name\": \"test.pdf\""));
        assert!(report.contains("\"Test Document\""));
    }

    #[test]
    fn test_export_report() {
        let analysis = create_sample_analysis();
        let temp_dir = std::env::temp_dir();
        let path = temp_dir.join("_test_report.txt");
        export_report(&analysis, &path, ReportFormat::Text).unwrap();
        assert!(path.exists());
        let content = fs::read_to_string(&path).unwrap();
        assert!(content.contains("PDF Analysis Report"));
        fs::remove_file(&path).unwrap_or(());
    }
}
