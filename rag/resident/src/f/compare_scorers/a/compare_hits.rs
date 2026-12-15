use crate::c::deviation::Deviation;
use crate::b::deviation_kind::DeviationKind;
use crate::a::hit_topk::HitTopk;
use crate::a::segment_id::SegmentId;
use crate::a::side::Side;
use std::cmp::Ord;
use std::convert::From;
use std::iter::Iterator;
use std::vec::Vec;
use crate::a::side::Side::Candidate;
use crate::a::side::Side::Reference;
use crate::b::deviation_kind::DeviationKind::CountMismatch;
use crate::b::deviation_kind::DeviationKind::RankMismatch;
use crate::b::deviation_kind::DeviationKind::ValueMismatch;

pub(crate) fn compare_hits(
    segment: SegmentId,
    query: usize,
    candidate: &[HitTopk],
    reference: &[HitTopk],
    tol: f32,
) -> Vec<Deviation> {
    let n = candidate.len().min(reference.len());
    let mut out = Vec::new();
    for i in 0..n {
        let (c, r) = (candidate[i], reference[i]);
        if !within(c.score, r.score, tol) {
            out.push(Deviation {
                segment,
                query,
                kind: ValueMismatch {
                    rank: i,
                    candidate: c.score,
                    reference: r.score,
                    diff: (f64::from(c.score) - f64::from(r.score)).abs() as f32,
                },
            });
        } else if c.offset != r.offset {
            let j = reference.iter().position(|h| h.offset == c.offset);
            let near_tie = j
                .is_some_and(|j| {
                    let (lo, hi) = (i.min(j), i.max(j));
                    (lo..hi)
                        .all(|m| within(reference[m].score, reference[m + 1].score, tol))
                });
            if !near_tie {
                out.push(Deviation {
                    segment,
                    query,
                    kind: RankMismatch {
                        rank: i,
                        candidate_offset: c.offset,
                        reference_offset: r.offset,
                        reference_rank_of_candidate: j,
                    },
                });
            }
        }
    }
    if candidate.len() != reference.len() {
        let missing_on = if candidate.len() < reference.len() {
            Candidate
        } else {
            Reference
        };
        out.push(Deviation {
            segment,
            query,
            kind: CountMismatch {
                candidate_len: candidate.len(),
                reference_len: reference.len(),
                from_rank: n,
                missing_on,
            },
        });
    }
    out
}

pub(crate) fn within(a: f32, b: f32, tol: f32) -> bool {
    (f64::from(a) - f64::from(b)).abs() <= f64::from(tol)
}
