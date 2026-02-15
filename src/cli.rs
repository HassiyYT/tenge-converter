use std::path::PathBuf;

use crate::error::AppError;

#[derive(Debug, Clone)]
pub enum Source {
    Live,
    HtmlFile(PathBuf),
}

impl Source {
    pub fn is_file(&self) -> bool {
        matches!(self, Source::HtmlFile(_))
    }
}

#[derive(Debug, Clone)]
pub struct Config {
    pub amount_kzt: f64,
    pub source: Source,
    pub primary_url: String,
    pub fallback_url: String,
    pub timeout_seconds: u64,
    pub verbose: bool,
    pub disable_fallback: bool,
}

pub fn parse_args<I>(args: I) -> Result<Config, AppError>
where
    I: IntoIterator<Item = String>,
{
    let mut iter = args.into_iter();
    let _binary_name = iter.next();

    let mut amount_kzt = None;
    let mut source = Source::Live;
    let mut primary_url = super::DEFAULT_PRODUCT_URL.to_string();
    let mut fallback_url = super::DEFAULT_MAIN_URL.to_string();
    let mut timeout_seconds = 15_u64;
    let mut verbose = false;
    let mut disable_fallback = false;

    while let Some(arg) = iter.next() {
        match arg.as_str() {
            "-h" | "--help" => {
                return Err(AppError::HelpRequested);
            }
            "-v" | "--verbose" => {
                verbose = true;
            }
            "--no-fallback" => {
                disable_fallback = true;
            }
            "--url" => {
                let value = iter.next().ok_or(AppError::MissingValue("--url"))?;
                primary_url = value;
            }
            "--main-url" => {
                let value = iter.next().ok_or(AppError::MissingValue("--main-url"))?;
                fallback_url = value;
            }
            "--timeout" => {
                let value = iter.next().ok_or(AppError::MissingValue("--timeout"))?;
                timeout_seconds = parse_timeout(&value)?;
            }
            "--html-file" => {
                let value = iter.next().ok_or(AppError::MissingValue("--html-file"))?;
                source = Source::HtmlFile(PathBuf::from(value));
            }
            _ if arg.starts_with('-') => {
                return Err(AppError::UnknownOption(arg));
            }
            _ => {
                if amount_kzt.is_some() {
                    return Err(AppError::UnknownOption(arg));
                }
                amount_kzt = Some(parse_amount(&arg)?);
            }
        }
    }

    let amount_kzt = amount_kzt.ok_or(AppError::MissingAmount)?;
    Ok(Config {
        amount_kzt,
        source,
        primary_url,
        fallback_url,
        timeout_seconds,
        verbose,
        disable_fallback,
    })
}

fn parse_amount(value: &str) -> Result<f64, AppError> {
    let normalized = value.trim().replace(',', ".");
    let amount = normalized
        .parse::<f64>()
        .map_err(|_| AppError::InvalidAmount(value.to_string()))?;
    if !amount.is_finite() || amount <= 0.0 {
        return Err(AppError::InvalidAmount(value.to_string()));
    }
    Ok(amount)
}

fn parse_timeout(value: &str) -> Result<u64, AppError> {
    let timeout = value
        .parse::<u64>()
        .map_err(|_| AppError::InvalidTimeout(value.to_string()))?;
    if timeout == 0 {
        return Err(AppError::InvalidTimeout(value.to_string()));
    }
    Ok(timeout)
}

pub fn usage() -> String {
    format!(
        "Usage:
  tenge-converter [OPTIONS] <KZT_AMOUNT>

Options:
  --url <URL>           Primary ggsel URL (default: {product})
  --main-url <URL>      Fallback ggsel URL (default: {main})
  --timeout <SECONDS>   curl timeout in seconds (default: 15)
  --html-file <PATH>    Read HTML from local file instead of network
  --no-fallback         Do not fetch fallback URL if parser fails
  -v, --verbose         Enable debug logs
  -h, --help            Show this help message",
        product = super::DEFAULT_PRODUCT_URL,
        main = super::DEFAULT_MAIN_URL
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args(values: &[&str]) -> Vec<String> {
        values.iter().map(|item| item.to_string()).collect()
    }

    #[test]
    fn parses_minimal_arguments() {
        let config = parse_args(args(&["bin", "1000"])).expect("valid config");
        assert!((config.amount_kzt - 1000.0).abs() < f64::EPSILON);
        assert!(matches!(config.source, Source::Live));
        assert_eq!(config.timeout_seconds, 15);
    }

    #[test]
    fn parses_file_source() {
        let config = parse_args(args(&["bin", "--html-file", "sample.html", "500"]))
            .expect("valid config");

        assert!(matches!(config.source, Source::HtmlFile(_)));
    }

    #[test]
    fn rejects_invalid_amount() {
        let error = parse_args(args(&["bin", "foo"])).expect_err("invalid amount expected");
        assert!(matches!(error, AppError::InvalidAmount(_)));
    }

    #[test]
    fn rejects_missing_amount() {
        let error = parse_args(args(&["bin", "--verbose"])).expect_err("missing amount");
        assert!(matches!(error, AppError::MissingAmount));
    }

    #[test]
    fn handles_help_flag() {
        let error = parse_args(args(&["bin", "--help"])).expect_err("help expected");
        assert!(matches!(error, AppError::HelpRequested));
    }
}
