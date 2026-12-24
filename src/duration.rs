use std::time::Duration;

/// Parses a wall-clock duration such as `500ms`, `5s`, `1.5m` or `1h`.
/// A bare number is read as seconds.
pub fn parse_duration(input: &str) -> Result<Duration, String> {
    let s = input.trim();
    if s.is_empty() {
        return Err("empty duration value".to_string());
    }

    let split = s
        .find(|c: char| !(c.is_ascii_digit() || c == '.'))
        .unwrap_or(s.len());
    let (num_part, unit_part) = s.split_at(split);

    let value: f64 = num_part
        .parse()
        .map_err(|_| format!("invalid number in duration '{input}'"))?;
    if !value.is_finite() {
        return Err(format!("duration must be a positive number: '{input}'"));
    }

    let seconds_per_unit = match unit_part.trim().to_ascii_lowercase().as_str() {
        "ms" => 0.001,
        "" | "s" | "sec" => 1.0,
        "m" | "min" => 60.0,
        "h" => 3600.0,
        other => return Err(format!("unknown duration unit '{other}' in '{input}'")),
    };

    Duration::try_from_secs_f64(value * seconds_per_unit)
        .map_err(|_| format!("duration out of range: '{input}'"))
}

pub fn format_duration(d: Duration) -> String {
    let ms = d.as_millis();
    if ms < 1000 {
        format!("{ms} ms")
    } else {
        format!("{:.2} s", d.as_secs_f64())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_units() {
        assert_eq!(parse_duration("500ms").unwrap(), Duration::from_millis(500));
        assert_eq!(parse_duration("5s").unwrap(), Duration::from_secs(5));
        assert_eq!(parse_duration("2m").unwrap(), Duration::from_secs(120));
        assert_eq!(parse_duration("1h").unwrap(), Duration::from_secs(3600));
    }

    #[test]
    fn bare_number_is_seconds() {
        assert_eq!(parse_duration("3").unwrap(), Duration::from_secs(3));
    }

    #[test]
    fn is_case_and_whitespace_insensitive() {
        assert_eq!(parse_duration(" 2S ").unwrap(), Duration::from_secs(2));
        assert_eq!(
            parse_duration("250 MS").unwrap(),
            Duration::from_millis(250)
        );
    }

    #[test]
    fn parses_fractional() {
        assert_eq!(parse_duration("1.5s").unwrap(), Duration::from_millis(1500));
    }

    #[test]
    fn rejects_garbage() {
        assert!(parse_duration("").is_err());
        assert!(parse_duration("abc").is_err());
        assert!(parse_duration("-1s").is_err());
        assert!(parse_duration("10d").is_err());
    }

    #[test]
    fn formats_short_and_long() {
        assert_eq!(format_duration(Duration::from_millis(500)), "500 ms");
        assert_eq!(format_duration(Duration::from_secs(2)), "2.00 s");
    }
}
