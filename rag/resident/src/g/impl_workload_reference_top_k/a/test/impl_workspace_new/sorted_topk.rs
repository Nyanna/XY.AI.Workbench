use crate::a::hit_topk::HitTopk;
use crate::b::top_k::TopK;
use std::iter::Iterator;
use std::vec::Vec;

pub(crate) fn sortedTopk(k: usize, items: &[(u64, f32)]) -> Vec<HitTopk> {
    let mut t = TopK::new(k);
    t.extend(items.iter().copied());
    t.into_sorted_vec()
}
