//! Numbers as GitHub reads and prints them.

/// A number and its text, as GitHub (.NET) converts them.
pub(super) struct NumberText;

impl NumberText {
    /// Text as a number the way GitHub reads it; NaN when it isn't one.
    pub(super) fn parse(text: &str) -> f64 {
        let text = text.trim();
        if text.is_empty() {
            return 0.0;
        }
        let (sign, digits) = Self::sign(text);
        sign * Self::magnitude(digits)
    }

    /// The sign of the text and the rest of it.
    fn sign(text: &str) -> (f64, &str) {
        match text.strip_prefix('-') {
            Some(rest) => (-1.0, rest),
            None => (1.0, text.strip_prefix('+').unwrap_or(text)),
        }
    }

    /// An unsigned number: `Infinity`, hex, octal or decimal; else NaN.
    fn magnitude(digits: &str) -> f64 {
        let radix = |prefix: &str, radix: u32| {
            digits
                .strip_prefix(prefix)
                .map(|rest| u32::from_str_radix(rest, radix))
        };
        if digits.eq_ignore_ascii_case("Infinity") {
            f64::INFINITY
        } else if let Some(parsed) = radix("0x", 16).or_else(|| radix("0o", 8))
        {
            parsed.map_or(f64::NAN, f64::from)
        } else if digits.chars().all(|c| "0123456789.eE+-".contains(c)) {
            digits.parse().unwrap_or(f64::NAN)
        } else {
            f64::NAN
        }
    }

    /// A number as .NET prints it: whole numbers bare, large and small in `E` form.
    pub(super) fn render(number: f64) -> String {
        if number.is_nan() {
            return "NaN".to_owned();
        }
        if number.is_infinite() {
            let sign = if number < 0.0 { "-" } else { "" };
            return format!("{sign}Infinity");
        }
        let magnitude = number.abs();
        if magnitude != 0.0 && !(1e-5..1e15).contains(&magnitude) {
            return Self::exponent(number);
        }
        let text = format!("{number}");
        text.strip_suffix(".0").map_or(text.clone(), str::to_owned)
    }

    /// `1.5E+20` for a number Rust prints as `1.5e20`.
    fn exponent(number: f64) -> String {
        let text = format!("{number:e}");
        let (mantissa, exponent) = text.split_once('e').unwrap_or((&text, "0"));
        let (sign, digits) = match exponent.strip_prefix('-') {
            Some(rest) => ('-', rest),
            None => ('+', exponent),
        };
        format!("{mantissa}E{sign}{digits:0>2}")
    }
}
