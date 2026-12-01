use crate::a::chunk_sizer::ChunkSizer;
use crate::b::impl_default_for_chunk_sizer::a::impl_chunk_sizer_new::a::default_max_len::DEFAULT_MAX_LEN;
use crate::b::impl_default_for_chunk_sizer::a::impl_chunk_sizer_new::a::default_min_len::DEFAULT_MIN_LEN;
use crate::b::impl_default_for_chunk_sizer::a::impl_chunk_sizer_new::a::default_target::DEFAULT_TARGET;

impl ChunkSizer {
    pub(crate) fn new() -> ChunkSizer {
        ChunkSizer::with_limits(DEFAULT_MIN_LEN, DEFAULT_MAX_LEN, DEFAULT_TARGET)
    }
}
