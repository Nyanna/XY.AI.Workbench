use crate::a::chunk_sizer::ChunkSizer;
use crate::b::impl_default_for_chunk_sizer::a::impl_chunk_sizer_new::a::default_min_len::DEFAULT_MIN_LEN;
use crate::b::impl_default_for_chunk_sizer::a::impl_chunk_sizer_new::a::default_target::DEFAULT_TARGET;
use std::option::Option::None;
use std::time::Duration;

#[test]
fn sizer_defaults_and_limits() {
    let s = ChunkSizer::new();
    assert_eq!(s.throughput(), None);
    assert_eq!(s.next_len(), DEFAULT_MIN_LEN);
    let s = ChunkSizer::with_limits(0, 0, Duration::ZERO);
    assert_eq!((s.min_len(), s.max_len()), (1, 1));
    let s = ChunkSizer::with_limits(10, 5, DEFAULT_TARGET);
    assert_eq!(s.max_len(), 10);
}
