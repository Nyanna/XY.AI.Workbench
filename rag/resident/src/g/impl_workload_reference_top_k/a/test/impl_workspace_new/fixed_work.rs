use crate::a::chunk_sizer::ChunkSizer;
use crate::b::impl_default_for_chunk_sizer::a::impl_chunk_sizer_new::a::default_target::DEFAULT_TARGET;

pub(crate) fn fixedWork(len: u32) -> ChunkSizer {
    ChunkSizer::with_limits(len, len, DEFAULT_TARGET)
}
