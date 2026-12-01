use crate::a::entry_id::EntryId;
use crate::c::scored_hit_result::ScoredHitResult;
use std::clone::Clone;
use std::cmp::PartialEq;
use std::string::String;
use std::vec::Vec;

#[non_exhaustive]
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum RamData {
    TextList(Vec<String>),
    TokenSequences(Vec<Vec<u32>>),
    Floats(Vec<f32>),
    HitList(Vec<(EntryId, f32)>),
    ScoredHitResult(ScoredHitResult),
}
