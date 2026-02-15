use crate::convert::validate_rate;
use crate::error::AppError;

const MAX_WINDOW_CHARS: usize = 220;
const MAX_DIRECT_RATE_RUB_PER_KZT: f64 = 5.0;
const MIN_RATE_RUB_PER_KZT: f64 = 0.0001;
const MAX_RATE_RUB_PER_KZT: f64 = 5.0;
const KZT_MARKERS: [&str; 2] = ["steam kzt", "kzt"];
const RUB_MARKERS: [&str; 3] = ["₽", "руб", "rub"];

pub fn extract_rub_per_kzt_rate(html: &str) -> Result<f64, AppError> {
    let normalized = normalize_html(html);
    let text = strip_tags(&normalized).to_lowercase();

    if let Some(value) = extract_rate_for_one_kzt(&text) {
        return validate_rate(value);
    }

    if let Some(value) = extract_rate_from_expression_pairs(&text) {
        return validate_rate(value);
    }

    Err(AppError::RateNotFound)
}

fn normalize_html(html: &str) -> String {
    html.replace("&nbsp;", " ")
        .replace('\u{00A0}', " ")
        .replace('\n', " ")
}

fn strip_tags(html: &str) -> String {
    let mut output = String::with_capacity(html.len());
    let mut inside_tag = false;

    for ch in html.chars() {
        match ch {
            '<' => inside_tag = true,
            '>' => {
                inside_tag = false;
                output.push(' ');
            }
            _ if !inside_tag => output.push(ch),
            _ => {}
        }
    }

    output
}

fn extract_rate_for_one_kzt(text: &str) -> Option<f64> {
    let anchors = ["1 steam kzt", "1 kzt"];
    for anchor in anchors {
        if let Some(value) = extract_rate_near_anchor(text, anchor) {
            return Some(value);
        }
    }
    None
}

fn extract_rate_near_anchor(text: &str, anchor: &str) -> Option<f64> {
    let mut offset = 0usize;
    while let Some(local_index) = text[offset..].find(anchor) {
        let index = offset + local_index;
        let anchor_end = index + anchor.len();
        let (start, end) = window_bounds(text, index, anchor_end);
        let window = &text[start..end];
        let relative_start = index - start;
        let relative_end = anchor_end - start;

        let before_anchor = &window[..relative_start];
        if let Some(value) = extract_last_number_before_markers(before_anchor, &RUB_MARKERS)
            .filter(|value| *value <= MAX_DIRECT_RATE_RUB_PER_KZT)
        {
            return Some(value);
        }

        let after_anchor = &window[relative_end..];
        if let Some(value) = extract_first_number_before_markers(after_anchor, &RUB_MARKERS)
            .filter(|value| *value <= MAX_DIRECT_RATE_RUB_PER_KZT)
        {
            return Some(value);
        }

        offset = anchor_end;
    }
    None
}

fn extract_rate_from_expression_pairs(text: &str) -> Option<f64> {
    let mut candidates: Vec<(f64, f64, usize)> = Vec::new();

    for connector in ["=", "for", "за"] {
        let mut offset = 0usize;
        while let Some(local_index) = text[offset..].find(connector) {
            let index = offset + local_index;
            let connector_end = index + connector.len();
            let (start, end) = window_bounds(text, index, connector_end);
            let window = &text[start..end];
            let relative_index = index - start;
            let relative_end = connector_end - start;

            let left = &window[..relative_index];
            let right = &window[relative_end..];

            if let Some((rate, kzt_amount)) = extract_pair_rate(left, right) {
                candidates.push((rate, kzt_amount, index));
            }

            offset = connector_end;
        }
    }

    if candidates.is_empty() {
        return None;
    }

    candidates.sort_by(|(rate_a, kzt_a, idx_a), (rate_b, kzt_b, idx_b)| {
        let one_kzt_a = (kzt_a - 1.0).abs();
        let one_kzt_b = (kzt_b - 1.0).abs();
        one_kzt_a
            .partial_cmp(&one_kzt_b)
            .unwrap_or(std::cmp::Ordering::Equal)
            .then_with(|| idx_a.cmp(idx_b))
            .then_with(|| {
                rate_a
                    .partial_cmp(rate_b)
                    .unwrap_or(std::cmp::Ordering::Equal)
            })
    });

    candidates.first().map(|(rate, _, _)| *rate)
}

fn extract_pair_rate(left: &str, right: &str) -> Option<(f64, f64)> {
    let left_kzt = extract_last_number_before_markers(left, &KZT_MARKERS);
    let left_rub = extract_last_number_before_markers(left, &RUB_MARKERS);
    let right_kzt = extract_first_number_before_markers(right, &KZT_MARKERS);
    let right_rub = extract_first_number_before_markers(right, &RUB_MARKERS);

    let candidates = [
        (left_kzt, right_rub),
        (right_kzt, left_rub),
        (left_kzt, left_rub),
        (right_kzt, right_rub),
    ];

    for (kzt, rub) in candidates {
        if let (Some(kzt_amount), Some(rub_amount)) = (kzt, rub) {
            if let Some(rate) = derive_rate(kzt_amount, rub_amount) {
                return Some((rate, kzt_amount));
            }
        }
    }

    None
}

fn extract_last_number(text: &str) -> Option<f64> {
    let mut last = None;
    let mut current = String::new();

    for ch in text.chars() {
        if ch.is_ascii_digit() || ch == '.' || ch == ',' {
            current.push(ch);
            continue;
        }

        if let Some(value) = parse_localized_number(&current) {
            last = Some(value);
        }
        current.clear();
    }

    if let Some(value) = parse_localized_number(&current) {
        last = Some(value);
    }

    last
}

fn parse_localized_number(value: &str) -> Option<f64> {
    let trimmed = value.trim_matches(|c: char| !c.is_ascii_digit() && c != '.' && c != ',');
    if trimmed.is_empty() {
        return None;
    }

    let normalized = trimmed.replace(',', ".");
    if normalized.chars().filter(|c| *c == '.').count() > 1 {
        return None;
    }

    normalized.parse::<f64>().ok()
}

fn window_bounds(text: &str, anchor_start: usize, anchor_end: usize) -> (usize, usize) {
    let start = clamp_to_char_boundary_left(text, anchor_start.saturating_sub(MAX_WINDOW_CHARS));
    let desired_end = anchor_end.saturating_add(MAX_WINDOW_CHARS).min(text.len());
    let end = clamp_to_char_boundary_right(text, desired_end);
    (start, end)
}

fn clamp_to_char_boundary_left(text: &str, mut index: usize) -> usize {
    while index > 0 && !text.is_char_boundary(index) {
        index -= 1;
    }
    index
}

fn clamp_to_char_boundary_right(text: &str, mut index: usize) -> usize {
    while index < text.len() && !text.is_char_boundary(index) {
        index += 1;
    }
    index
}

fn derive_rate(kzt_amount: f64, rub_amount: f64) -> Option<f64> {
    if !kzt_amount.is_finite() || !rub_amount.is_finite() {
        return None;
    }
    if kzt_amount <= 0.0 || rub_amount <= 0.0 {
        return None;
    }

    let rate = rub_amount / kzt_amount;
    if (MIN_RATE_RUB_PER_KZT..=MAX_RATE_RUB_PER_KZT).contains(&rate) {
        return Some(rate);
    }
    None
}

fn extract_last_number_before_markers(text: &str, markers: &[&str]) -> Option<f64> {
    let mut found: Option<usize> = None;
    for marker in markers {
        if let Some(index) = text.rfind(marker) {
            found = Some(found.map_or(index, |value| value.max(index)));
        }
    }

    found.and_then(|index| extract_last_number(&text[..index]))
}

fn extract_first_number_before_markers(text: &str, markers: &[&str]) -> Option<f64> {
    let mut found: Option<usize> = None;
    for marker in markers {
        if let Some(index) = text.find(marker) {
            found = Some(found.map_or(index, |value| value.min(index)));
        }
    }

    found.and_then(|index| extract_last_number(&text[..index]))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_rate_from_simple_formula() {
        let html = r#"
            <div>1 Steam KZT = 0,187 ₽</div>
        "#;
        let rate = extract_rub_per_kzt_rate(html).expect("rate");
        assert!((rate - 0.187).abs() < f64::EPSILON);
    }

    #[test]
    fn parses_rate_from_textual_block() {
        let html = r#"
            <section>
                <span>Buy balance for Kazakhstan region</span>
                <strong>0.192 RUB for 1 Steam KZT</strong>
            </section>
        "#;

        let rate = extract_rub_per_kzt_rate(html).expect("rate");
        assert!((rate - 0.192).abs() < f64::EPSILON);
    }

    #[test]
    fn rejects_missing_rate() {
        let html = "<html><body>No KZT conversion on this page.</body></html>";
        let error = extract_rub_per_kzt_rate(html).expect_err("expected error");
        assert!(matches!(error, AppError::RateNotFound));
    }

    #[test]
    fn ignores_ui_price_labels_and_uses_explicit_one_kzt_rate() {
        let html = r#"
            <div>I'll pay, ₽</div>
            <button>200 ₽</button>
            <div>I'll get, Steam KZT</div>
            <div>1 Steam KZT = 0.18 ₽</div>
        "#;

        let rate = extract_rub_per_kzt_rate(html).expect("rate");
        assert!((rate - 0.18).abs() < f64::EPSILON);
    }

    #[test]
    fn derives_rate_from_expression_pair() {
        let html = r#"
            <div>180 ₽ за 1000 Steam KZT</div>
        "#;

        let rate = extract_rub_per_kzt_rate(html).expect("rate");
        assert!((rate - 0.18).abs() < f64::EPSILON);
    }

    #[test]
    fn handles_utf8_cyrillic_without_panicking() {
        let long_cyrillic = "пополнение steam казахстан тенге ".repeat(300);
        let html = format!("<div>{long_cyrillic}</div><div>180 ₽ за 1000 steam kzt</div>");

        let rate = extract_rub_per_kzt_rate(&html).expect("rate");
        assert!((rate - 0.18).abs() < f64::EPSILON);
    }
}
