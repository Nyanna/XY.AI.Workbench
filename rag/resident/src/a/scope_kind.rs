use std::clone::Clone;
use std::cmp::Eq;
use std::cmp::PartialEq;
use std::marker::Copy;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub(crate) enum ScopeKind {
    All,
    Range,
    Set,
    Subtree,
    Prefix,
    Centroid,
}
