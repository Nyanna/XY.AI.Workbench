use std::clone::Clone;
use std::cmp::Eq;
use std::cmp::PartialEq;
use std::marker::Copy;
#[non_exhaustive]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) enum DataShape {
    TextList,
    TokenSequences,
    Floats,
    HitList,
    ScoredHitResult,
    FileIndex,
}
