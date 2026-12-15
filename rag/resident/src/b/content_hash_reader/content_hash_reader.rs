use crate::a::fnv_offset::FNV_OFFSET;
use crate::b::content_hash_reader::a::read_block_size::READ_BLOCK_SIZE;
use crate::a::fnv1a64_extend::fnv1a64_extend;
use std::cmp::PartialEq;
use std::io::ErrorKind;
use std::io::Read;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::io::ErrorKind::Interrupted;
use std::io::Result;

/// Streaming variant of `content_hash`; reads in blocks and retries on `Interrupted`.
pub(crate) fn content_hash_reader<R: Read>(mut r: R) -> Result<u64> {
    let mut buf = vec![0u8; READ_BLOCK_SIZE];
    let mut state = FNV_OFFSET;
    loop {
        match r.read(&mut buf) {
            Ok(0) => return Ok(state),
            Ok(n) => {
                let chunk = buf.get(..n).unwrap_or(&buf);
                state = fnv1a64_extend(state, chunk);
            }
            Err(e) if e.kind() == Interrupted => continue,
            Err(e) => return Err(e),
        }
    }
}

#[cfg(test)]
#[path = "test/content_hash_reader.rs"]
mod tests;
