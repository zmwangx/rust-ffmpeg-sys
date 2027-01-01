//! How a value of one of FFmpeg's enums is printed. build.rs writes the `Debug` of each, with its names in the header's
//! order: of names with the same number the first counts.

use core::cmp::Reverse;
use core::fmt::{Formatter, Result};

/// The value's name, or `AVPixelFormat(9999)` where it has none.
pub(crate) fn value(f: &mut Formatter<'_>, ty: &str, value: i64, names: &[(&str, i64)]) -> Result {
    match names.iter().find(|(_, number)| *number == value) {
        Some((name, _)) => f.write_str(name),
        None => write!(f, "{ty}({value})"),
    }
}

/// The names of the flags that are set, with `|` between them. Bits that no name covers come last, as a number.
pub(crate) fn flags(f: &mut Formatter<'_>, ty: &str, value: i64, names: &[(&str, i64)]) -> Result {
    let mut left = value;
    let mut separator = "";
    // A name for several bits says more than the names of each, so it goes first.
    while let Some((name, number)) = names
        .iter()
        .filter(|(_, number)| *number != 0 && left & number == *number)
        .min_by_key(|(_, number)| Reverse(number.count_ones()))
    {
        write!(f, "{separator}{name}")?;
        separator = "|";
        left &= !number;
    }
    if left == 0 && value != 0 {
        return Ok(());
    }
    f.write_str(separator)?;
    self::value(f, ty, left, names)
}
