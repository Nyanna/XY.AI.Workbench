use crate::a::chunk_sizer::ChunkSizer;
use crate::b::impl_default_for_chunk_sizer::a::impl_chunk_sizer_new::a::default_min_len::DEFAULT_MIN_LEN;
use std::time::Duration;

#[test]
fn sizer_zero_elapsed_saturates() {
    let mut s = ChunkSizer::with_limits(1, u32::MAX, Duration::from_secs(1000));
    s.observe(u32::MAX, Duration::ZERO);
    assert_eq!(s.next_len(), u32::MAX);
    let mut s = ChunkSizer::new();
    s.observe(1, Duration::from_secs(3600));
    assert_eq!(s.next_len(), DEFAULT_MIN_LEN);
}
