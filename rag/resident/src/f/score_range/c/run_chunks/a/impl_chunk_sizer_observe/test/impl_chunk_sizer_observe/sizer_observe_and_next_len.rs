use crate::a::chunk_sizer::ChunkSizer;
use std::option::Option::None;
use std::option::Option::Some;
use std::time::Duration;

#[test]
fn sizer_observe_and_next_len() {
    let mut s = ChunkSizer::with_limits(1, 1_000_000, Duration::from_millis(2));
    s.observe(0, Duration::from_secs(1));
    assert_eq!(s.throughput(), None);
    s.observe(1000, Duration::from_secs(1));
    assert_eq!(s.throughput(), Some(1000.0));
    assert_eq!(s.next_len(), 2);
    s.observe(2000, Duration::from_secs(1));
    let t = s.throughput().unwrap();
    assert!((t - 1300.0).abs() < 1e-9);
}
