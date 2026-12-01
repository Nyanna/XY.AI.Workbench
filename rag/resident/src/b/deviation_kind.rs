use crate::a::side::Side;
use std::clone::Clone;
use std::cmp::PartialEq;
use std::option::Option;

#[derive(Debug, Clone, PartialEq)]
pub(crate) enum DeviationKind {
    CountMismatch {
        candidate_len: usize,
        reference_len: usize,
        from_rank: usize,
        missing_on: Side,
    },
    ValueMismatch { rank: usize, candidate: f32, reference: f32, diff: f32 },
    RankMismatch {
        rank: usize,
        candidate_offset: u64,
        reference_offset: u64,
        reference_rank_of_candidate: Option<usize>,
    },
}
