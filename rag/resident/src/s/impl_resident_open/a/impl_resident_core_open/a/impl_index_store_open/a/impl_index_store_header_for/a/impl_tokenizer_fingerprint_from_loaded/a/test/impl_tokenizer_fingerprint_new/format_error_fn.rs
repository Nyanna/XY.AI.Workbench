use crate::c::decode_error::DecodeError::Format;
use crate::c::decode_error::DecodeError;
use crate::b::format_error::FormatError;

pub(crate) fn format_error(e: DecodeError) -> FormatError {
    match e {
        Format(f) => f,
        other => panic!("expected format error, got {other:?}"),
    }
}
