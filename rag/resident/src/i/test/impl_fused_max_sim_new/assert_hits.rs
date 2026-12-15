use crate::a::hit_topk::HitTopk;
use std::iter::Iterator;
use std::vec::Vec;

pub(crate) fn assert_hits(got: &[Vec<HitTopk>], want: &[Vec<(u64, f32)>]) {
    assert_eq!(got.len(), want.len());
    for (g, w) in got.iter().zip(want) {
        assert_eq!(g.len(), w.len());
        for (a, b) in g.iter().zip(w) {
            assert_eq!(a.offset, b.0);
            assert!(
                (a.score - b.1).abs() <= 1e-4 * (1.0 + b.1.abs()), "{} vs {}", a.score, b
                .1
            );
        }
    }
}
