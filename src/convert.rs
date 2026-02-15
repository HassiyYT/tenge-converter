use crate::error::AppError;

const MIN_VALID_RATE_RUB_PER_KZT: f64 = 0.0001;
const MAX_VALID_RATE_RUB_PER_KZT: f64 = 5.0;

pub fn calculate_payable_rub(amount_kzt: f64, rub_per_kzt_rate: f64) -> f64 {
    let raw_value = amount_kzt * rub_per_kzt_rate;
    round_up_to_kopecks(raw_value)
}

pub fn validate_rate(rate: f64) -> Result<f64, AppError> {
    if !rate.is_finite()
        || !(MIN_VALID_RATE_RUB_PER_KZT..=MAX_VALID_RATE_RUB_PER_KZT).contains(&rate)
    {
        return Err(AppError::InvalidRate(rate.to_string()));
    }

    Ok(rate)
}

fn round_up_to_kopecks(value: f64) -> f64 {
    let kopecks = (value * 100.0).ceil();
    kopecks / 100.0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn payable_rounds_up_to_kopecks() {
        let rub = calculate_payable_rub(1234.0, 0.187);
        assert!((rub - 230.76).abs() < f64::EPSILON);
    }

    #[test]
    fn validate_rate_rejects_non_positive_values() {
        assert!(validate_rate(0.0).is_err());
        assert!(validate_rate(-1.0).is_err());
    }

    #[test]
    fn validate_rate_rejects_implausibly_large_value() {
        assert!(validate_rate(200.0).is_err());
    }

    #[test]
    fn validate_rate_accepts_positive_values() {
        let result = validate_rate(0.181).expect("valid rate");
        assert!((result - 0.181).abs() < f64::EPSILON);
    }
}
