use crate::a::len_bytes::LEN_BYTES;
use crate::b::min_bytes::MIN_BYTES;
use crate::a::meta_error::MetaError;
use crate::a::meta_fields::MetaFields;
use crate::a::tail_bytes::TAIL_BYTES;
use std::borrow::ToOwned;
use std::convert::TryFrom;
use std::default::Default;
use std::ops::Index;
use std::option::Option::Some;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
pub(crate) fn decode_meta(bytes: &[u8]) -> Result<MetaFields, MetaError> {
    if bytes.is_empty() {
        return Ok(MetaFields::default());
    }
    let have = bytes.len();
    let Some(head) = bytes.get(..LEN_BYTES) else {
        return Err(MetaError::Truncated {
            needed: MIN_BYTES,
            have,
        });
    };
    let name_len = read_u64Meta(head);
    let needed = MIN_BYTES.saturating_add(name_len);
    let rest = &bytes[LEN_BYTES..];
    let Some(name_len) = usize::try_from(name_len).ok().filter(|&n| n <= rest.len())
    else {
        return Err(MetaError::Truncated {
            needed,
            have,
        });
    };
    let (name, tail) = rest.split_at(name_len);
    if tail.len() < TAIL_BYTES {
        return Err(MetaError::Truncated {
            needed,
            have,
        });
    }
    let extension = decode_extension(&tail[TAIL_BYTES..], needed, have)?;
    let target_file = std::str::from_utf8(name).map_err(|_| MetaError::Utf8)?.to_owned();
    Ok(MetaFields {
        target_file,
        char_start: read_u64Meta(&tail[..8]),
        char_end: read_u64Meta(&tail[8..16]),
        extension,
    })
}
/// Decodes the optional length-prefixed extension that follows the fixed tail.
pub(crate) fn decode_extension(
    rest: &[u8],
    needed: u64,
    have: usize,
) -> Result<Vec<u8>, MetaError> {
    if rest.is_empty() {
        return Ok(Vec::new());
    }
    let needed = needed.saturating_add(LEN_BYTES as u64);
    let Some(head) = rest.get(..LEN_BYTES) else {
        return Err(MetaError::Truncated {
            needed,
            have,
        });
    };
    let declared = read_u64Meta(head);
    let body = &rest[LEN_BYTES..];
    let Some(len) = usize::try_from(declared).ok().filter(|&n| n <= body.len()) else {
        return Err(MetaError::Truncated {
            needed: needed.saturating_add(declared),
            have,
        });
    };
    if body.len() > len {
        return Err(MetaError::Trailing {
            extra: body.len() - len,
        });
    }
    Ok(body.to_vec())
}
pub(crate) fn read_u64Meta(bytes: &[u8]) -> u64 {
    let mut buf = [0u8; 8];
    buf.copy_from_slice(&bytes[..8]);
    u64::from_le_bytes(buf)
}
#[cfg(test)]
#[path = "test/decode_meta.rs"]
mod tests;
use std::vec::Vec;
