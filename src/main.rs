use std::path::{Path, PathBuf};
use std::process;

use clap::{Parser, Subcommand};

mod analyzer;
mod error;
mod parser;
mod report;

use error::PdfError;
use report::ReportFormat;

/// A powerful PDF analysis tool for extracting metadata, text, and structural
/// information from PDF files. Supports multiple output formats and comparison.
#[derive(Parser)]
#[command(name = "pdf-analyzer")]
#[command(about = "PDF Analysis Tool - extract metadata, text, and structure")]
#[command(long_about = None)]
#[command(version)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Analyze a PDF file and generate a comprehensive report
    Analyze {
        /// Path to the PDF file
        file: PathBuf,

        /// Output format: text (default), markdown, or json
        #[arg(short, long, default_value = "text")]
        format: String,

        /// Output file path (if not specified, prints to stdout)
        #[arg(short, long)]
        output: Option<PathBuf>,
    },

    /// Compare two PDF files
    Compare {
        /// Path to the first PDF file
        file1: PathBuf,

        /// Path to the second PDF file
        file2: PathBuf,

        /// Output format: text (default), markdown, or json
        #[arg(short, long, default_value = "text")]
        format: String,

        /// Output file path (if not specified, prints to stdout)
        #[arg(short, long)]
        output: Option<PathBuf>,
    },

    /// Display information about a PDF file (quick summary)
    Info {
        /// Path to the PDF file
        file: PathBuf,
    },

    /// Extract text content from a PDF file
    Extract {
        /// Path to the PDF file
        file: PathBuf,

        /// Output file path (if not specified, prints to stdout)
        #[arg(short, long)]
        output: Option<PathBuf>,
    },

    /// List all fonts used in a PDF file
    Fonts {
        /// Path to the PDF file
        file: PathBuf,
    },

    /// List all images in a PDF file
    Images {
        /// Path to the PDF file
        file: PathBuf,
    },
}

fn main() {
    let cli = Cli::parse();

    let result = match &cli.command {
        Commands::Analyze {
            file,
            format,
            output,
        } => run_analyze(file, format, output),
        Commands::Compare {
            file1,
            file2,
            format,
            output,
        } => run_compare(file1, file2, format, output),
        Commands::Info { file } => run_info(file),
        Commands::Extract { file, output } => run_extract(file, output),
        Commands::Fonts { file } => run_fonts(file),
        Commands::Images { file } => run_images(file),
    };

    match result {
        Ok(_) => {}
        Err(e) => {
            eprintln!("Error: {}", e);
            process::exit(1);
        }
    }
}

/// Run the analyze command.
fn run_analyze(file: &Path, format: &str, output: &Option<PathBuf>) -> error::Result<()> {
    let fmt = ReportFormat::from_str(format).ok_or_else(|| {
        PdfError::InvalidInput(format!(
            "Unknown format '{}'. Use: text, markdown, or json",
            format
        ))
    })?;

    let result = analyzer::analyze(file)?;

    match output {
        Some(path) => {
            report::export_report(&result, path, fmt)?;
            println!("Report saved to: {}", path.display());
        }
        None => {
            let report_str = report::generate_report(&result, fmt)?;
            println!("{}", report_str);
        }
    }

    Ok(())
}

/// Run the compare command.
fn run_compare(
    file1: &Path,
    file2: &Path,
    format: &str,
    output: &Option<PathBuf>,
) -> error::Result<()> {
    let fmt = ReportFormat::from_str(format).ok_or_else(|| {
        PdfError::InvalidInput(format!(
            "Unknown format '{}'. Use: text, markdown, or json",
            format
        ))
    })?;

    let result = analyzer::compare(file1, file2)?;

    match output {
        Some(path) => {
            report::export_comparison_report(&result, path, fmt)?;
            println!("Comparison report saved to: {}", path.display());
        }
        None => {
            let report_str = report::generate_comparison_report(&result, fmt)?;
            println!("{}", report_str);
        }
    }

    Ok(())
}

/// Run the info command - display a quick summary.
fn run_info(file: &Path) -> error::Result<()> {
    let result = analyzer::analyze(file)?;
    let d = &result.document;
    let meta = &d.metadata;
    let ts = &result.text_stats;
    let s = &result.structure;

    println!("╔══════════════════════════════════════════════╗");
    println!("║         PDF Quick Information               ║");
    println!("╠══════════════════════════════════════════════╣");
    println!("║ File:      {:42} ║", d.file_name);
    println!("║ Size:      {:>10} bytes                 ║", d.file_size);
    println!("║ Version:   {:42} ║", meta.pdf_version);
    println!(
        "║ Pages:     {:>10}                        ║",
        ts.total_pages
    );
    println!(
        "║ Words:     {:>10}                        ║",
        ts.total_words
    );
    println!(
        "║ Chars:     {:>10}                        ║",
        ts.total_chars
    );
    println!("║ Fonts:     {:>10}                        ║", s.font_count);
    println!(
        "║ Images:    {:>10}                        ║",
        s.image_count
    );
    println!(
        "║ Objects:   {:>10}                        ║",
        s.object_summary.total_objects
    );
    println!("╠══════════════════════════════════════════════╣");

    if let Some(title) = &meta.title {
        println!("║ Title:     {:42} ║", truncate(title, 42));
    }
    if let Some(author) = &meta.author {
        println!("║ Author:    {:42} ║", truncate(author, 42));
    }
    if let Some(creator) = &meta.creator {
        println!("║ Creator:   {:42} ║", truncate(creator, 42));
    }
    if let Some(producer) = &meta.producer {
        println!("║ Producer:  {:42} ║", truncate(producer, 42));
    }

    println!("╚══════════════════════════════════════════════╝");

    if !result.warnings.is_empty() {
        println!("\nWarnings:");
        for w in &result.warnings {
            println!("  - {}", w);
        }
    }

    if ts.empty_pages > 0 {
        println!(
            "\nNote: {} page(s) have no extractable text.",
            ts.empty_pages
        );
    }

    Ok(())
}

/// Run the extract command.
fn run_extract(file: &Path, output: &Option<PathBuf>) -> error::Result<()> {
    let result = analyzer::analyze(file)?;
    let mut text = String::new();

    for page in &result.document.pages {
        if !text.is_empty() {
            text.push_str(&format!("\n\n--- Page {} ---\n\n", page.page_number));
        } else {
            text.push_str(&format!("--- Page {} ---\n\n", page.page_number));
        }
        text.push_str(&page.text_content);
    }

    match output {
        Some(path) => {
            std::fs::write(path, &text).map_err(|e| PdfError::Report {
                message: format!("Failed to write extracted text to {}", path.display()),
                detail: Some(e.to_string()),
            })?;
            println!("Text extracted to: {}", path.display());
        }
        None => {
            println!("{}", text);
        }
    }

    Ok(())
}

/// Run the fonts command.
fn run_fonts(file: &Path) -> error::Result<()> {
    let result = analyzer::analyze(file)?;

    if result.document.fonts.is_empty() {
        println!("No fonts found in '{}'.", result.document.file_name);
        return Ok(());
    }

    println!("Fonts in '{}':", result.document.file_name);
    println!("----------------------------------------------------");
    println!(
        "{:<20} {:<15} {:<10} {:<8} {:<10}",
        "Name", "Type", "Encoding", "Embedded", "Pages"
    );
    println!("----------------------------------------------------");

    for font in &result.document.fonts {
        let enc = font.encoding.as_deref().unwrap_or("default");
        let embedded = if font.embedded { "yes" } else { "no" };
        let pages: Vec<String> = font.pages_used.iter().map(|p| p.to_string()).collect();
        println!(
            "{:<20} {:<15} {:<10} {:<8} {:<10}",
            truncate(&font.name, 18),
            truncate(&font.font_type, 13),
            truncate(enc, 8),
            embedded,
            pages.join(",")
        );
    }

    println!("----------------------------------------------------");
    println!("Total: {} unique font(s)", result.document.fonts.len());

    Ok(())
}

/// Run the images command.
fn run_images(file: &Path) -> error::Result<()> {
    let result = analyzer::analyze(file)?;

    if result.document.images.is_empty() {
        println!("No images found in '{}'.", result.document.file_name);
        return Ok(());
    }

    println!("Images in '{}':", result.document.file_name);
    println!("----------------------------------------------------");
    println!(
        "{:<15} {:>8} {:>8} {:<12} {:>8}",
        "Object ID", "Width", "Height", "Color Space", "Page"
    );
    println!("----------------------------------------------------");

    for img in &result.document.images {
        let w = img.width.map_or("?".to_string(), |v| v.to_string());
        let h = img.height.map_or("?".to_string(), |v| v.to_string());
        let cs = img.color_space.as_deref().unwrap_or("Unknown");
        println!(
            "{:<15} {:>8} {:>8} {:<12} {:>8}",
            truncate(&img.object_id, 13),
            w,
            h,
            truncate(cs, 10),
            img.page_number
        );
    }

    println!("----------------------------------------------------");
    println!("Total: {} image(s)", result.document.images.len());

    Ok(())
}

/// Truncate a string to a maximum width, appending "..." if needed.
fn truncate(s: &str, max_width: usize) -> String {
    if s.len() <= max_width {
        s.to_string()
    } else {
        format!("{}...", &s[..max_width.saturating_sub(3)])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_truncate_short() {
        assert_eq!(truncate("hello", 10), "hello");
    }

    #[test]
    fn test_truncate_long() {
        let result = truncate("hello world this is long", 10);
        assert_eq!(result.len(), 10);
        assert!(result.ends_with("..."));
    }

    #[test]
    fn test_truncate_exact() {
        assert_eq!(truncate("hello", 5), "hello");
    }
}
