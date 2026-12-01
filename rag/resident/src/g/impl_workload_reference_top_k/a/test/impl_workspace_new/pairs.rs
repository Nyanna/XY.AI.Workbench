use crate::a::hit_topk::HitTopk;
use std::iter::Iterator;
use std::vec::Vec;

pub(crate) fn pairs(hits: &[HitTopk]) -> Vec<(u64, f32)> {
    hits.iter().map(|h| (h.offset, h.score)).collect()
}
