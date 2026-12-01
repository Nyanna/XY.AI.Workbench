use crate::a::len_bytes::LEN_BYTES;
use crate::a::tail_bytes::TAIL_BYTES;

pub(crate) const MIN_BYTES: u64 = (LEN_BYTES + TAIL_BYTES) as u64;
