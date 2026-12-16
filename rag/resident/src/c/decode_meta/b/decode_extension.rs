use crate::a::len_bytes::LEN_BYTES;
use crate::a::meta_error::MetaError;
use crate::c::decode_meta::a::read_u64_meta::read_u64Meta;
use crate::a::meta_error::MetaError::Trailing;
use crate::a::meta_error::MetaError::Truncated;
use std::convert::TryFrom;
use std::ops::Index;
use std::option::Option::Some;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::vec::Vec;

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
        return Err(Truncated {
            needed,
            have,
        });
    };
    let declared = read_u64Meta(head);
    let body = &rest[LEN_BYTES..];
    let Some(len) = usize::try_from(declared).ok().filter(|&n| n <= body.len()) else {
        return Err(Truncated {
            needed: needed.saturating_add(declared),
            have,
        });
    };
    if body.len() > len {
        return Err(Trailing {
            extra: body.len() - len,
        });
    }
    Ok(body.to_vec())
}
