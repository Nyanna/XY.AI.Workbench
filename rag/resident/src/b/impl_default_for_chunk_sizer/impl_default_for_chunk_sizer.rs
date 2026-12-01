use crate::a::chunk_sizer::ChunkSizer;
use std::default::Default;

impl Default for ChunkSizer {
    fn default() -> Self {
        ChunkSizer::new()
    }
}
