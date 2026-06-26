use std::fmt;

#[derive(Debug)]
#[allow(dead_code)]
pub enum PdfError {
    Io(std::io::Error),
    Parse {
        message: String,
        detail: Option<String>,
    },
    Analysis {
        message: String,
        detail: Option<String>,
    },
    Report {
        message: String,
        detail: Option<String>,
    },
    InvalidInput(String),
}

impl fmt::Display for PdfError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            PdfError::Io(err) => write!(f, "I/O error: {}", err),
            PdfError::Parse { message, detail } => {
                if let Some(d) = detail {
                    write!(f, "Parse error: {} - {}", message, d)
                } else {
                    write!(f, "Parse error: {}", message)
                }
            }
            PdfError::Analysis { message, detail } => {
                if let Some(d) = detail {
                    write!(f, "Analysis error: {} - {}", message, d)
                } else {
                    write!(f, "Analysis error: {}", message)
                }
            }
            PdfError::Report { message, detail } => {
                if let Some(d) = detail {
                    write!(f, "Report error: {} - {}", message, d)
                } else {
                    write!(f, "Report error: {}", message)
                }
            }
            PdfError::InvalidInput(msg) => write!(f, "Invalid input: {}", msg),
        }
    }
}

impl std::error::Error for PdfError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            PdfError::Io(err) => Some(err),
            _ => None,
        }
    }
}

impl From<std::io::Error> for PdfError {
    fn from(err: std::io::Error) -> Self {
        PdfError::Io(err)
    }
}

pub type Result<T> = std::result::Result<T, PdfError>;
