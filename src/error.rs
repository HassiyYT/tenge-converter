use std::error::Error;
use std::fmt;

#[derive(Debug)]
pub enum AppError {
    HelpRequested,
    MissingAmount,
    MissingValue(&'static str),
    UnknownOption(String),
    InvalidAmount(String),
    InvalidTimeout(String),
    MissingCurl(std::io::Error),
    CurlFailed {
        status_code: Option<i32>,
        stderr: String,
    },
    Io(std::io::Error),
    RateNotFound,
    InvalidRate(String),
}

impl fmt::Display for AppError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            AppError::HelpRequested => write!(f, "help requested"),
            AppError::MissingAmount => write!(f, "missing required KZT amount argument"),
            AppError::MissingValue(flag) => write!(f, "missing value for option `{flag}`"),
            AppError::UnknownOption(option) => write!(f, "unknown option `{option}`"),
            AppError::InvalidAmount(value) => {
                write!(f, "invalid KZT amount `{value}`; expected a positive number")
            }
            AppError::InvalidTimeout(value) => {
                write!(f, "invalid timeout `{value}`; expected a positive integer")
            }
            AppError::MissingCurl(source) => {
                write!(f, "failed to start `curl`; ensure curl is installed: {source}")
            }
            AppError::CurlFailed {
                status_code,
                stderr,
            } => {
                let code = status_code
                    .map(|value| value.to_string())
                    .unwrap_or_else(|| "unknown".to_string());
                write!(f, "curl failed with exit code {code}: {stderr}")
            }
            AppError::Io(source) => write!(f, "I/O error: {source}"),
            AppError::RateNotFound => {
                write!(f, "unable to find ggsel KZT->RUB rate in page content")
            }
            AppError::InvalidRate(value) => {
                write!(f, "parsed invalid rate value `{value}` from page content")
            }
        }
    }
}

impl Error for AppError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            AppError::MissingCurl(source) => Some(source),
            AppError::Io(source) => Some(source),
            _ => None,
        }
    }
}

impl From<std::io::Error> for AppError {
    fn from(value: std::io::Error) -> Self {
        AppError::Io(value)
    }
}
