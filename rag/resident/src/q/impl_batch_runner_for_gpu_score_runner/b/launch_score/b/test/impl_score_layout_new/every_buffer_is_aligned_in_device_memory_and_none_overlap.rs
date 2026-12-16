use crate::q::impl_batch_runner_for_gpu_score_runner::b::launch_score::a::score_layout::ScoreLayout;

#[test]
fn every_buffer_is_aligned_in_device_memory_and_none_overlap() {
    for origin in 0..64u64 {
        for (slots, dim) in [(1, 8), (5, 384), (100, 384), (1000, 4096)] {
            let layout = ScoreLayout::new(slots, dim, origin);
            for offset in [layout.slots, layout.query, layout.scores, layout.counters] {
                assert_eq!((origin as usize + offset) % 16, 0, "origin {origin}");
            }
            assert!(layout.slots + slots * 4 <= layout.query);
            assert!(layout.query + dim * 4 <= layout.scores);
            assert!(layout.scores + slots * 4 <= layout.counters);
            assert!(layout.counters + 16 <= layout.len);
            assert!(layout.len <= ScoreLayout::new(slots, dim, 0).len + 16);
        }
    }
}
