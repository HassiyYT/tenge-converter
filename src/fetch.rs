use std::fs;
use std::process::Command;

use crate::cli::Source;
use crate::error::AppError;
use crate::logging::Logger;

pub fn load_html(
    source: &Source,
    url: &str,
    timeout_seconds: u64,
    logger: &Logger,
) -> Result<String, AppError> {
    match source {
        Source::Live => fetch_from_url(url, timeout_seconds, logger),
        Source::HtmlFile(path) => {
            logger.debug(&format!("Loading HTML fixture: {}", path.display()));
            Ok(fs::read_to_string(path)?)
        }
    }
}

fn fetch_from_url(url: &str, timeout_seconds: u64, logger: &Logger) -> Result<String, AppError> {
    logger.debug(&format!(
        "Fetching URL with curl (timeout={}s): {url}",
        timeout_seconds
    ));

    let output = Command::new("curl")
        .arg("--silent")
        .arg("--show-error")
        .arg("--location")
        .arg("--fail")
        .arg("--max-time")
        .arg(timeout_seconds.to_string())
        .arg(url)
        .output()
        .map_err(AppError::MissingCurl)?;

    if !output.status.success() {
        return Err(AppError::CurlFailed {
            status_code: output.status.code(),
            stderr: String::from_utf8_lossy(&output.stderr).trim().to_string(),
        });
    }

    let html = String::from_utf8_lossy(&output.stdout).to_string();
    if html.trim().is_empty() {
        return Err(AppError::RateNotFound);
    }
    Ok(html)
}
