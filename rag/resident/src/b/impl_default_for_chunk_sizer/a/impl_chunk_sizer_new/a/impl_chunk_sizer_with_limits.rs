use crate::a::chunk_sizer::ChunkSizer;
use std::cmp::Ord;
use std::option::Option::None;
use std::time::Duration;

impl ChunkSizer {
    pub(crate) fn with_limits(min_len: u32, max_len: u32, target: Duration) -> ChunkSizer {
        let min_len = min_len.max(1);
        ChunkSizer {
            min_len,
            max_len: max_len.max(min_len),
            target,
            throughput: None,
        }
    }
}
