use crate::a::arena_kind::ArenaKind;
use std::clone::Clone;
use std::cmp::Eq;
use std::cmp::PartialEq;
use std::marker::Copy;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Arena {
    pub(crate) kind: ArenaKind,
    pub(crate) capacity: u64,
}
