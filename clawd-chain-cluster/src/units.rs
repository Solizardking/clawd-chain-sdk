//! CLAWD unit conversion. CLAWD has 9 decimals, like SOL: 1 CLAWD is
//! 1_000_000_000 lamports. Parsing is exact decimal arithmetic (no floats).

/// Number of decimal places of the native token.
pub const CLAWD_DECIMALS: u8 = 9;

/// Lamports in one CLAWD.
pub const LAMPORTS_PER_CLAWD: u64 = 1_000_000_000;

/// Ticker symbol of the native token.
pub const CLAWD_SYMBOL: &str = "CLAWD";

/// Errors from [`parse_clawd`].
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum UnitError {
    #[error("empty amount")]
    Empty,
    #[error("invalid character in amount")]
    InvalidCharacter,
    #[error("more than 9 decimal places")]
    TooManyDecimals,
    #[error("amount does not fit in u64 lamports")]
    Overflow,
}

/// Formats lamports as a CLAWD decimal string with trailing zeros removed,
/// for example `68_550_000_000` -> `"68.55"` and `69_000_000_000` -> `"69"`.
pub fn format_clawd(lamports: u64) -> String {
    let whole = lamports / LAMPORTS_PER_CLAWD;
    let frac = lamports % LAMPORTS_PER_CLAWD;
    if frac == 0 {
        return whole.to_string();
    }
    let frac = format!("{frac:09}");
    format!("{whole}.{}", frac.trim_end_matches('0'))
}

/// Like [`format_clawd`] with a ` CLAWD` suffix.
pub fn format_clawd_with_symbol(lamports: u64) -> String {
    format!("{} {CLAWD_SYMBOL}", format_clawd(lamports))
}

/// Parses a CLAWD decimal string (an optional trailing ` CLAWD` is accepted)
/// into lamports. Underscores and commas are not accepted.
pub fn parse_clawd(input: &str) -> Result<u64, UnitError> {
    let s = input.trim();
    let s = s.strip_suffix(CLAWD_SYMBOL).map(str::trim_end).unwrap_or(s);
    if s.is_empty() {
        return Err(UnitError::Empty);
    }
    let (whole, frac) = match s.split_once('.') {
        Some((w, f)) => (w, f),
        None => (s, ""),
    };
    if whole.is_empty() && frac.is_empty() {
        return Err(UnitError::Empty);
    }
    if !whole.bytes().all(|b| b.is_ascii_digit()) || !frac.bytes().all(|b| b.is_ascii_digit()) {
        return Err(UnitError::InvalidCharacter);
    }
    if frac.len() > CLAWD_DECIMALS as usize {
        return Err(UnitError::TooManyDecimals);
    }
    let whole: u64 = if whole.is_empty() {
        0
    } else {
        whole.parse().map_err(|_| UnitError::Overflow)?
    };
    let mut frac_lamports: u64 = 0;
    for (i, b) in frac.bytes().enumerate() {
        frac_lamports += u64::from(b - b'0') * 10u64.pow(8 - i as u32);
    }
    whole
        .checked_mul(LAMPORTS_PER_CLAWD)
        .and_then(|w| w.checked_add(frac_lamports))
        .ok_or(UnitError::Overflow)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn format_examples() {
        assert_eq!(format_clawd(0), "0");
        assert_eq!(format_clawd(1), "0.000000001");
        assert_eq!(format_clawd(69_000_000_000), "69");
        assert_eq!(format_clawd(68_550_000_000), "68.55");
        assert_eq!(format_clawd(u64::MAX), "18446744073.709551615");
    }

    #[test]
    fn parse_examples() {
        assert_eq!(parse_clawd("69"), Ok(69_000_000_000));
        assert_eq!(parse_clawd("69 CLAWD"), Ok(69_000_000_000));
        assert_eq!(parse_clawd("68.55"), Ok(68_550_000_000));
        assert_eq!(parse_clawd(".5"), Ok(500_000_000));
        assert_eq!(parse_clawd("0.000000001"), Ok(1));
        assert_eq!(parse_clawd("18446744073.709551615"), Ok(u64::MAX));
        assert_eq!(
            parse_clawd("18446744073.709551616"),
            Err(UnitError::Overflow)
        );
        assert_eq!(parse_clawd("1.0000000001"), Err(UnitError::TooManyDecimals));
        assert_eq!(parse_clawd("-1"), Err(UnitError::InvalidCharacter));
        assert_eq!(parse_clawd("1e9"), Err(UnitError::InvalidCharacter));
        assert_eq!(parse_clawd(""), Err(UnitError::Empty));
        assert_eq!(parse_clawd("."), Err(UnitError::Empty));
    }

    #[test]
    fn round_trip() {
        for l in [
            0u64,
            1,
            7,
            10,
            999_999_999,
            1_000_000_000,
            123_456_789_012,
            u64::MAX,
        ] {
            assert_eq!(parse_clawd(&format_clawd(l)), Ok(l));
        }
    }
}
