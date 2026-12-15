use crate::c::decode_error::DecodeError;
use crate::b::format_error::FormatError;
use crate::c::decode_error::DecodeError::Format;

pub(crate) fn format_error(e: DecodeError) -> FormatError {
    match e {
        Format(f) => f,
        other => panic!("expected format error, got {other:?}"),
    }
}
