#![forbid(unsafe_code)]

mod cli;
mod convert;
mod error;
mod fetch;
mod logging;
mod parse;

use std::process::ExitCode;

use cli::Config;
use convert::calculate_payable_rub;
use error::AppError;
use fetch::load_html;
use logging::Logger;
use parse::extract_rub_per_kzt_rate;

const DEFAULT_PRODUCT_URL: &str =
    "https://ggsel.net/catalog/product/avtopopolnenie-steam-kazaxstan-tenge-kzt-4841114";
const DEFAULT_MAIN_URL: &str = "https://ggsel.net/";

fn run(config: Config) -> Result<(), AppError> {
    let logger = Logger::new(config.verbose);
    logger.info("Starting conversion");

    let primary_html = load_html(
        &config.source,
        &config.primary_url,
        config.timeout_seconds,
        &logger,
    )?;

    let rate = match extract_rub_per_kzt_rate(&primary_html) {
        Ok(value) => value,
        Err(primary_error) => {
            if config.source.is_file() || config.disable_fallback {
                return Err(primary_error);
            }

            logger.warn(&format!(
                "Failed to parse rate from primary URL, trying fallback: {}",
                primary_error
            ));

            let fallback_html = load_html(
                &config.source,
                &config.fallback_url,
                config.timeout_seconds,
                &logger,
            )?;
            extract_rub_per_kzt_rate(&fallback_html)?
        }
    };

    logger.info(&format!("Detected ggsel rate: 1 KZT = {rate:.6} RUB"));
    let payable_rub = calculate_payable_rub(config.amount_kzt, rate);

    println!("KZT requested: {:.2}", config.amount_kzt);
    println!("Detected rate: 1 KZT = {:.6} RUB", rate);
    println!("RUB to pay via SBP: {:.2}", payable_rub);
    Ok(())
}

fn main() -> ExitCode {
    match cli::parse_args(std::env::args()) {
        Ok(config) => match run(config) {
            Ok(()) => ExitCode::SUCCESS,
            Err(error) => {
                eprintln!("Error: {error}");
                ExitCode::from(1)
            }
        },
        Err(AppError::HelpRequested) => {
            println!("{}", cli::usage());
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("Error: {error}");
            eprintln!();
            eprintln!("{}", cli::usage());
            ExitCode::from(2)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn run_returns_parse_error_for_invalid_html_file() {
        let config = Config {
            amount_kzt: 100.0,
            source: cli::Source::HtmlFile("Cargo.toml".into()),
            primary_url: DEFAULT_PRODUCT_URL.to_string(),
            fallback_url: DEFAULT_MAIN_URL.to_string(),
            timeout_seconds: 10,
            verbose: false,
            disable_fallback: false,
        };

        let error = run(config).expect_err("expected parse error");
        assert!(matches!(error, AppError::RateNotFound));
    }
}
