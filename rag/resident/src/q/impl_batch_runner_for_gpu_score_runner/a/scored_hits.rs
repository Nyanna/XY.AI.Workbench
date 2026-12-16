use crate::a::scoring::Scoring::DotProduct;
use crate::a::scoring::Scoring::NegEuclidean;
use crate::a::entry_id::EntryId;
use crate::b::hit_result::HitResult;
use crate::b::ring_entry::RingEntry;
use crate::a::scoring::Scoring;
use crate::a::dot_cpu::dotCpu;
use std::iter::Iterator;
use std::ops::Div;
use std::ops::Mul;
use std::vec::Vec;

/// Scores of `ring[i]` from its dot product with the query and, for the scorings that need
/// them, the squared norms of query and document: the CPU reference's formulas.
pub(crate) fn scored_hits(
    scoring: Scoring,
    query: &[f32],
    ring: &[RingEntry],
    dots: &[f32],
    document_norms: &[f32],
) -> Vec<HitResult> {
    let query_norm = dotCpu(query, query);
    ring.iter()
        .zip(dots)
        .enumerate()
        .map(|(i, (item, dot))| {
            let document_norm = document_norms.get(i).copied().unwrap_or(0.0);
            let score = match scoring {
                DotProduct => *dot,
                NegEuclidean => {
                    -(query_norm - 2.0 * dot + document_norm).max(0.0).sqrt()
                }
                _ => {
                    let (na, nb) = (query_norm.sqrt(), document_norm.sqrt());
                    if na == 0.0 || nb == 0.0 { 0.0 } else { dot / (na * nb) }
                }
            };
            HitResult {
                id: item.entry,
                score,
                stale: item.stale,
            }
        })
        .collect()
}

#[cfg(test)]
#[path = "test/scored_hits.rs"]
mod tests;
