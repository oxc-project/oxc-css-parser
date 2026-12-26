use super::token;
use crate::error::ErrorKind;

impl TryFrom<token::Number<'_>> for i32 {
    type Error = ErrorKind;

    fn try_from(token::Number { raw }: token::Number) -> Result<Self, ErrorKind> {
        raw.parse::<Self>().map_err(|_| ErrorKind::ExpectInteger)
    }
}
