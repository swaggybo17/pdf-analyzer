# PDF Analyzer

A powerful command-line PDF analysis tool written in Rust. Extracts metadata, text content, structure information, and readability scores from PDF files. Supports multiple output formats and PDF comparison.

## Features

- **PDF Analysis** — Comprehensive analysis including metadata, text statistics, structure analysis, font information, image detection, and readability scores
- **Text Extraction** — Extract all text content from PDF pages
- **Font Listing** — List all unique fonts with type, encoding, and embedding status
- **Image Detection** — List all images with dimensions and color space information
- **PDF Comparison** — Compare two PDF files side by side
- **Multiple Output Formats** — Text, Markdown, and JSON reports
- **Report Export** — Save analysis results directly to files

## Requirements

- **Rust** 1.70 or later (for building from source)
- **Operating System**: Windows, macOS, or Linux

## Installation

### Build from source

```bash
# Clone or navigate to the project directory
cd pdf-analyzer

# Build the release version
cargo build --release

# The binary will be at target/release/pdf_analyzer.exe (Windows)
# or target/release/pdf_analyzer (Linux/macOS)
```

### Quick test

```bash
# Verify the tool works
cargo run -- --help
```

## Usage

### Analyze a PDF file

Generate a comprehensive analysis report:

```bash
# Text report (default)
pdf_analyzer analyze report.pdf

# Markdown report
pdf_analyzer analyze report.pdf --format markdown

# JSON report
pdf_analyzer analyze report.pdf --format json

# Save to file
pdf_analyzer analyze report.pdf --format markdown --output report.md
```

### Display quick info

Show a terminal table with key information:

```bash
pdf_analyzer info document.pdf
```

### Extract text content

Extract all text from the PDF:

```bash
# Print to stdout
pdf_analyzer extract document.pdf

# Save to file
pdf_analyzer extract document.pdf --output extracted.txt
```

### List fonts

Display all unique fonts used in the PDF:

```bash
pdf_analyzer fonts document.pdf
```

### List images

Display all images found in the PDF:

```bash
pdf_analyzer images document.pdf
```

### Compare two PDFs

Compare two PDF files and show differences:

```bash
# Text comparison
pdf_analyzer compare file1.pdf file2.pdf

# Markdown comparison
pdf_analyzer compare file1.pdf file2.pdf --format markdown

# Save comparison report
pdf_analyzer compare file1.pdf file2.pdf --format json --output comparison.json
```

## Output Format Examples

### Text Report (default)

```
PDF Analysis Report
====================
File: sample.pdf
Size: 123456 bytes
PDF Version: 1.7

Metadata
--------
  Title:    Sample Document
  Author:   John Doe
  ...

Text Statistics
---------------
Total Pages:     10
Total Words:     5432
...

Structure Analysis
------------------
Total Objects:     142
Stream Objects:    45
...
```

### Markdown Report

Generates a well-formatted Markdown document with tables for metadata, statistics, and per-page breakdown.

### JSON Report

Produces a structured JSON output suitable for programmatic consumption by other tools.

## Project Structure

```
pdf-analyzer/
├── Cargo.toml          # Project manifest and dependencies
├── README.md           # This file
├── src/
│   ├── main.rs         # CLI entry point with clap argument parsing
│   ├── error.rs        # Custom error types and Result alias
│   ├── parser.rs       # PDF document parsing and data extraction
│   ├── analyzer.rs     # Analysis engine: text stats, structure, readability
│   └── report.rs       # Report generation (Text, Markdown, JSON)
```

### Module Overview

| Module | Description | Key Types |
|--------|-------------|-----------|
| `error` | Custom error handling with `PdfError` enum | `PdfError`, `Result<T>` |
| `parser` | PDF file parsing and data extraction | `Document`, `Metadata`, `PageInfo`, `FontInfo`, `ImageInfo`, `ObjectSummary` |
| `analyzer` | Statistical analysis and comparison engine | `AnalysisResult`, `TextStats`, `StructureAnalysis`, `ReadabilityScores`, `ComparisonResult` |
| `report` | Multi-format report generation | `ReportFormat` |
| `main` | CLI interface using clap derive | `Cli`, `Commands` |

## Rust Features Demonstrated

- **Ownership & Borrowing**: Careful use of references throughout the codebase; the parser returns owned `Document` while analysis functions borrow data
- **Struct & Enum**: Extensive use of structs for data modeling; `PdfError` enum with multiple variants, `ReportFormat` enum, `Object` pattern matching from lopdf
- **Trait**: `Display` and `Error` traits for `PdfError`, `Serialize`/`Deserialize` derives for all data types
- **Generics**: `Result<T>` type alias, `HashMap<K, V>` usage
- **Lifetimes**: Used in function signatures where references are returned from borrowed data
- **Pattern Matching**: Extensive use of `if let` and `match` for error handling and PDF object type dispatching
- **Error Handling**: Custom `Result<T>` type, proper error propagation with `?`, no unwrap/expect in production code
- **Modules**: 4 modules plus the main binary, each with clear responsibilities
- **Testing**: 15 unit tests covering core functionality
- **Clippy Clean**: Passes `cargo clippy` with no warnings
- **Formatted**: Passes `cargo fmt`

## Dependencies

| Crate | Version | Purpose |
|-------|---------|---------|
| `lopdf` | 0.34 | PDF file parsing and manipulation |
| `clap` | 4 | CLI argument parsing with derive macros |
| `serde` | 1 | Serialization framework for JSON output |
| `serde_json` | 1 | JSON report generation |
| `chrono` | 0.4 | Date and time handling |

## Testing

```bash
# Run all tests
cargo test

# Run with verbose output
cargo test -- --nocapture
```

## Development

```bash
# Format code
cargo fmt

# Run linter
cargo clippy

# Build
cargo build

# Build release
cargo build --release
```

## License

This project is created as a course project for Rust Programming.
