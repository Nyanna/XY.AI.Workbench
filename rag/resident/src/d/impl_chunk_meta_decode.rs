use crate::a::chunk_meta_version::CHUNK_META_VERSION;
use crate::a::chunk_meta_version_nanos::CHUNK_META_VERSION_NANOS;
use crate::a::chunk_meta::ChunkMeta;
use crate::a::meta_error::MetaError;
use crate::a::meta_fields::MetaFields;
use crate::c::decode_meta::decode_meta::decode_meta;
use crate::a::meta_error::MetaError::Trailing;
use crate::a::meta_error::MetaError::Truncated;
use crate::a::meta_error::MetaError::Utf8;
use crate::a::meta_error::MetaError::Version;
use std::borrow::ToOwned;
use std::convert::TryFrom;
use std::ops::Fn;
use std::ops::Index;
use std::option::Option::None;
use std::option::Option::Some;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::str::from_utf8;

impl ChunkMeta {
    /// Inverse of `encode`. Truncation inside the extension is reported relative to the
    /// extension bytes.
    pub(crate) fn decode(bytes: &[u8]) -> Result<ChunkMeta, MetaError> {
        const HEAD: usize = 9;
        const TAIL: usize = 28;
        let fields = decode_meta(bytes)?;
        let ext = fields.extension.as_slice();
        let have = ext.len();
        let Some(&version) = ext.first() else {
            return Err(Truncated {
                needed: HEAD as u64,
                have,
            });
        };
        if version != CHUNK_META_VERSION && version != CHUNK_META_VERSION_NANOS {
            return Err(Version {
                expected: CHUNK_META_VERSION,
                found: version,
            });
        }
        let field = move |at: usize, len: usize| {
            ext.get(at..at + len)
                .ok_or(Truncated {
                    needed: (at + len) as u64,
                    have,
                })
        };
        let u32_at = move |at: usize| {
            field(at, 4).map(|b| u32::from_le_bytes([b[0], b[1], b[2], b[3]]))
        };
        let bytes8_at = move |at: usize| {
            field(at, 8).map(|b| [b[0], b[1], b[2], b[3], b[4], b[5], b[6], b[7]])
        };
        let declared = u64::from_le_bytes(bytes8_at(1)?);
        let Some(root_len) = usize::try_from(declared).ok().filter(|&n| n <= have) else {
            return Err(Truncated {
                needed: declared.saturating_add((HEAD + TAIL) as u64),
                have,
            });
        };
        let has_nanos = version == CHUNK_META_VERSION_NANOS;
        let total = HEAD + root_len + TAIL + if has_nanos { 4 } else { 0 };
        if have < total {
            return Err(Truncated {
                needed: total as u64,
                have,
            });
        }
        if have > total {
            return Err(Trailing {
                extra: have - total,
            });
        }
        let root = from_utf8(&ext[HEAD..HEAD + root_len])
            .map_err(|_| Utf8)?
            .to_owned();
        let at = HEAD + root_len;
        Ok(ChunkMeta {
            path: fields.target_file,
            root,
            byte_start: fields.char_start,
            byte_end: fields.char_end,
            line_start: u32_at(at)?,
            line_end: u32_at(at + 4)?,
            chunk: u32_at(at + 8)?,
            file_len: u64::from_le_bytes(bytes8_at(at + 12)?),
            mtime_secs: i64::from_le_bytes(bytes8_at(at + 20)?),
            mtime_nanos: if has_nanos { Some(u32_at(at + TAIL)?) } else { None },
        })
    }
}

#[cfg(test)]
#[path = "test/impl_chunk_meta_decode.rs"]
mod tests;
