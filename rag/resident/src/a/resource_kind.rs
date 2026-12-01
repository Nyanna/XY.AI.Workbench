use std::clone::Clone;
use std::cmp::Eq;
use std::cmp::Ord;
use std::cmp::PartialEq;
use std::cmp::PartialOrd;
use std::marker::Copy;

#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub(crate) enum ResourceKind {
    Tokenizer,
    Normalizer,
    Encoder,
    Scorer,
    Index,
    CrossEncoder,
}
