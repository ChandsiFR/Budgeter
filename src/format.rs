//! Money, percent and date parsing/formatting.

use chrono::NaiveDate;

/// Largest single amount accepted anywhere in the app: 999 999 999,99 €.
pub const MAX_AMOUNT_CENTS: i64 = 99_999_999_999;

/// Thousands separator (narrow no-break space) used for display.
pub const GROUP_SEP: char = '\u{202f}';
/// Proper minus sign used for negative amounts.
pub const MINUS_SIGN: char = '\u{2212}';

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MoneyError {
    Empty,
    Invalid,
    TooManyDecimals,
    TooLarge,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PercentError {
    Invalid,
    OutOfRange,
}

/// Normalise a user-entered amount: strip whitespace and apostrophe grouping.
fn clean_amount(input: &str) -> String {
    input
        .trim_matches(|c: char| c.is_whitespace() || c == ' ' || c == '\u{00a0}' || c == '\u{202f}')
        .chars()
        .filter(|c| !matches!(c, ' ' | '\u{00a0}' | '\u{202f}' | '\'' | '\u{2019}'))
        .collect()
}

fn digits_to_i128(digits: &str) -> Option<i128> {
    let mut value: i128 = 0;
    for c in digits.chars() {
        let d = c.to_digit(10)?;
        value = value.checked_mul(10)?.checked_add(i128::from(d))?;
    }
    Some(value)
}

/// Validate a grouped integer part: `1–3` digits in the first group, then
/// groups of exactly three, separated by `sep`.
fn parse_grouped_int(part: &str, sep: char) -> Option<i128> {
    let mut groups = part.split(sep);
    let first = groups.next()?;
    if first.is_empty() || first.len() > 3 || !first.chars().all(|c| c.is_ascii_digit()) {
        return None;
    }
    let mut digits = String::from(first);
    for group in groups {
        if group.len() != 3 || !group.chars().all(|c| c.is_ascii_digit()) {
            return None;
        }
        digits.push_str(group);
    }
    digits_to_i128(&digits)
}

/// Parse a non-negative euro amount into integer cents.
///
/// Accepts French and English decimal styles: `1850`, `1850,5`, `1850.50`,
/// `1 850,50`, `1.850,50`, `1,850.50`, `1.850.000`. Negative signs, currency
/// symbols, letters and malformed grouping are rejected.
pub fn parse_money_cents(input: &str) -> Result<i64, MoneyError> {
    if input
        .trim_matches(|c: char| c.is_whitespace() || c == ' ' || c == '\u{00a0}' || c == '\u{202f}')
        .is_empty()
    {
        return Err(MoneyError::Empty);
    }

    let cleaned = clean_amount(input);
    if cleaned.is_empty() {
        return Err(MoneyError::Invalid);
    }
    if !cleaned
        .chars()
        .all(|c| c.is_ascii_digit() || c == '.' || c == ',')
    {
        return Err(MoneyError::Invalid);
    }
    if !cleaned.chars().any(|c| c.is_ascii_digit()) {
        return Err(MoneyError::Invalid);
    }

    let dots = cleaned.matches('.').count();
    let commas = cleaned.matches(',').count();

    // Decide which separator (if any) is the decimal separator and which is
    // purely thousands grouping. With both kinds present, the rightmost wins
    // as decimal. With one kind repeated, it is grouping. With one separator
    // total, it is the decimal separator.
    let (dec_pos, grouping): (Option<usize>, Option<char>) = if dots > 0 && commas > 0 {
        let dot_pos = cleaned.rfind('.').ok_or(MoneyError::Invalid)?;
        let comma_pos = cleaned.rfind(',').ok_or(MoneyError::Invalid)?;
        if dot_pos > comma_pos {
            (Some(dot_pos), Some(','))
        } else {
            (Some(comma_pos), Some('.'))
        }
    } else if dots + commas == 1 {
        (cleaned.find(['.', ',']), None)
    } else if dots > 0 {
        (None, Some('.'))
    } else if commas > 0 {
        (None, Some(','))
    } else {
        (None, None)
    };

    let integer_part = if let Some(pos) = dec_pos {
        let int_part = &cleaned[..pos];
        match grouping {
            Some(sep) => parse_grouped_int(int_part, sep).ok_or(MoneyError::Invalid)?,
            None => {
                if int_part.is_empty() || !int_part.chars().all(|c| c.is_ascii_digit()) {
                    return Err(MoneyError::Invalid);
                }
                digits_to_i128(int_part).ok_or(MoneyError::TooLarge)?
            }
        }
    } else if let Some(sep) = grouping {
        parse_grouped_int(&cleaned, sep).ok_or(MoneyError::Invalid)?
    } else {
        digits_to_i128(&cleaned).ok_or(MoneyError::TooLarge)?
    };

    let frac_digits = if let Some(pos) = dec_pos {
        let frac = &cleaned[pos + 1..];
        if frac.is_empty() || !frac.chars().all(|c| c.is_ascii_digit()) {
            return Err(MoneyError::Invalid);
        }
        if frac.len() > 2 {
            return Err(MoneyError::TooManyDecimals);
        }
        frac
    } else {
        ""
    };

    let frac_value = match frac_digits.len() {
        0 => 0,
        1 => {
            frac_digits
                .parse::<i128>()
                .map_err(|_| MoneyError::Invalid)?
                * 10
        }
        2 => frac_digits
            .parse::<i128>()
            .map_err(|_| MoneyError::Invalid)?,
        _ => return Err(MoneyError::TooManyDecimals),
    };

    let cents = integer_part
        .checked_mul(100)
        .and_then(|v| v.checked_add(frac_value))
        .ok_or(MoneyError::TooLarge)?;
    if cents > i128::from(MAX_AMOUNT_CENTS) {
        return Err(MoneyError::TooLarge);
    }
    i64::try_from(cents).map_err(|_| MoneyError::TooLarge)
}

/// Like [`parse_money_cents`], but blank input means zero (income fields).
pub fn parse_money_or_zero(input: &str) -> Result<i64, MoneyError> {
    if input
        .trim_matches(|c: char| c.is_whitespace() || c == ' ' || c == '\u{00a0}' || c == '\u{202f}')
        .is_empty()
    {
        Ok(0)
    } else {
        parse_money_cents(input)
    }
}

fn group_digits(digits: &str) -> String {
    let len = digits.len();
    let first = if len.is_multiple_of(3) { 3 } else { len % 3 };
    let mut out = String::with_capacity(len + len / 3);
    out.push_str(&digits[..first]);
    let mut i = first;
    while i < len {
        out.push(GROUP_SEP);
        out.push_str(&digits[i..i + 3]);
        i += 3;
    }
    out
}

/// Format cents with French grouping and decimal comma, no currency symbol:
/// `1 850,00`, `−100,00`.
pub fn format_money_plain(cents: i64) -> String {
    let abs: u128 = cents.unsigned_abs().into();
    let whole = abs / 100;
    let frac = abs % 100;
    let sign = if cents < 0 {
        String::from(MINUS_SIGN)
    } else {
        String::new()
    };
    format!(
        "{}{}{}{:02}",
        sign,
        group_digits(&whole.to_string()),
        ',',
        frac
    )
}

/// Format cents with the currency symbol after a narrow no-break space:
/// `1 850,00 €`.
pub fn format_money(cents: i64, symbol: &str) -> String {
    format!("{}{}{}", format_money_plain(cents), GROUP_SEP, symbol)
}

/// Parse a whole-number percentage between 0 and 100.
pub fn parse_percent(input: &str) -> Result<u8, PercentError> {
    let trimmed = input.trim();
    if trimmed.is_empty() || !trimmed.chars().all(|c| c.is_ascii_digit()) {
        return Err(PercentError::Invalid);
    }
    let value: u32 = trimmed.parse().map_err(|_| PercentError::OutOfRange)?;
    if value > 100 {
        return Err(PercentError::OutOfRange);
    }
    Ok(value as u8)
}

/// Format a date in French numeric order: `DD/MM/YYYY`.
pub fn format_date_fr(date: NaiveDate) -> String {
    date.format("%d/%m/%Y").to_string()
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::NaiveDate;

    #[test]
    fn parses_valid_money_inputs() {
        let cases = [
            ("1850", 185000),
            ("1850,5", 185050),
            ("1850.50", 185050),
            ("1 850,50", 185050),
            ("1\u{202f}850,50", 185050),
            ("1\u{00a0}850,50", 185050),
            ("1.850,50", 185050),
            ("1,850.50", 185050),
            ("1.850.000", 185000000),
            ("0,01", 1),
            ("999999999,99", MAX_AMOUNT_CENTS),
            (" 520 ", 52000),
        ];
        for (input, expected) in cases {
            assert_eq!(parse_money_cents(input), Ok(expected), "input: {input:?}");
        }
    }

    #[test]
    fn rejects_blank_money_inputs_as_empty() {
        for input in ["", "   ", "\u{202f}"] {
            assert_eq!(
                parse_money_cents(input),
                Err(MoneyError::Empty),
                "input: {input:?}"
            );
        }
    }

    #[test]
    fn rejects_malformed_money_inputs() {
        for input in [
            ",", ".", " , ", "-5", "€5", "abc", "1,2,3", "1.2.3", "1.85.0", "1,,00",
        ] {
            assert_eq!(
                parse_money_cents(input),
                Err(MoneyError::Invalid),
                "input: {input:?}"
            );
        }
    }

    #[test]
    fn rejects_money_with_too_many_decimals() {
        for input in ["12,345", "12.345", "1,2345"] {
            assert_eq!(
                parse_money_cents(input),
                Err(MoneyError::TooManyDecimals),
                "input: {input:?}"
            );
        }
    }

    #[test]
    fn rejects_money_above_the_cap() {
        for input in ["1000000000", "1.000.000.000,00"] {
            assert_eq!(
                parse_money_cents(input),
                Err(MoneyError::TooLarge),
                "input: {input:?}"
            );
        }
    }

    #[test]
    fn parse_money_or_zero_allows_blank() {
        assert_eq!(parse_money_or_zero(""), Ok(0));
        assert_eq!(parse_money_or_zero("   "), Ok(0));
        assert_eq!(parse_money_or_zero("520"), Ok(52000));
        assert_eq!(parse_money_or_zero("abc"), Err(MoneyError::Invalid));
        assert_eq!(parse_money_or_zero("1000000000"), Err(MoneyError::TooLarge));
    }

    #[test]
    fn formats_money_french_style() {
        assert_eq!(format_money(185000, "€"), "1\u{202f}850,00\u{202f}€");
        assert_eq!(format_money(52050, "€"), "520,50\u{202f}€");
        assert_eq!(format_money(0, "€"), "0,00\u{202f}€");
        assert_eq!(format_money(-10000, "€"), "−100,00\u{202f}€");
        assert_eq!(
            format_money(123456789, "£"),
            "1\u{202f}234\u{202f}567,89\u{202f}£"
        );
    }

    #[test]
    fn formats_money_plain() {
        assert_eq!(format_money_plain(185000), "1\u{202f}850,00");
        assert_eq!(format_money_plain(0), "0,00");
        assert_eq!(format_money_plain(-10000), "−100,00");
    }

    #[test]
    fn parses_percent() {
        assert_eq!(parse_percent("20"), Ok(20));
        assert_eq!(parse_percent("0"), Ok(0));
        assert_eq!(parse_percent("100"), Ok(100));
        assert_eq!(parse_percent(" 20 "), Ok(20));
        for input in ["", "20,5", "-1", "abc"] {
            assert_eq!(
                parse_percent(input),
                Err(PercentError::Invalid),
                "input: {input:?}"
            );
        }
        assert_eq!(parse_percent("101"), Err(PercentError::OutOfRange));
    }

    #[test]
    fn formats_french_dates() {
        let dec = NaiveDate::from_ymd_opt(2026, 12, 5).unwrap();
        let jan = NaiveDate::from_ymd_opt(2027, 1, 31).unwrap();
        assert_eq!(format_date_fr(dec), "05/12/2026");
        assert_eq!(format_date_fr(jan), "31/01/2027");
    }
}
