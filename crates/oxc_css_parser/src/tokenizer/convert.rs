use super::token;
use crate::error::ErrorKind;
use std::num::IntErrorKind;

/// `.` or `e` makes a number a non-integer (https://drafts.csswg.org/css-syntax-3/#consume-number).
/// An integer outside `i32` is still valid CSS, so it clamps, as in `cssparser`.
impl TryFrom<token::Number<'_>> for i32 {
    type Error = ErrorKind;

    fn try_from(token::Number { raw }: token::Number) -> Result<Self, ErrorKind> {
        // Checked first: `parse` reports an overflow before it reaches a later `.` or `e`
        if raw.bytes().any(|b| matches!(b, b'.' | b'e' | b'E')) {
            return Err(ErrorKind::ExpectInteger);
        }
        raw.parse::<Self>().or_else(|err| match err.kind() {
            IntErrorKind::PosOverflow => Ok(Self::MAX),
            IntErrorKind::NegOverflow => Ok(Self::MIN),
            _ => Err(ErrorKind::ExpectInteger),
        })
    }
}
