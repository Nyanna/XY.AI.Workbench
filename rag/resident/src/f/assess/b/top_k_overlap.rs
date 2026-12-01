use crate::a::hit_topk::HitTopk;
use crate::a::length_mismatch::LengthMismatch;
use crate::b::top_k::TopK;
use crate::f::assess::a::check_lengths::check_lengths;
use std::collections::HashSet;
use std::iter::Iterator;
use std::result::Result::Ok;
use std::result::Result;
use std::vec::Vec;

pub(crate) fn top_k_overlap(reference: &[f32], candidate: &[f32], k: usize) -> Result<f64, LengthMismatch> {
    check_lengths(reference, candidate)?;
    let ref_hits = top_positions(reference, k);
    if ref_hits.is_empty() {
        return Ok(1.0);
    }
    let cand: HashSet<u64> = top_positions(candidate, k).iter().map(|h| h.offset).collect();
    let common = ref_hits.iter().filter(|h| cand.contains(&h.offset)).count();
    Ok(common as f64 / ref_hits.len() as f64)
}

pub(crate) fn top_positions(scores: &[f32], k: usize) -> Vec<HitTopk> {
    let mut top = TopK::new(k);
    for (i, s) in scores.iter().enumerate() {
        top.push(i as u64, *s);
    }
    top.into_sorted_vec()
}

#[cfg(test)]
#[path = "test/top_k_overlap.rs"]
mod tests;
