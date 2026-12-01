use crate::a::arena_kind::ArenaKind;
use std::clone::Clone;
use std::cmp::Eq;
use std::cmp::PartialEq;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum FreeError {
    ForeignArena { expected: ArenaKind, found: ArenaKind },
    UnknownRegion,
    AlreadyFreed,
    Mismatch,
}
