use crate::a::arena_kind::ArenaKind;
use std::convert::TryFrom;
use std::option::Option;

impl ArenaKind {
    /// Unknown id yields `None`.
    pub(crate) fn from_id(id: u32) -> Option<ArenaKind> {
        Self::ALL.get(usize::try_from(id).ok()?).copied()
    }
}

#[cfg(test)]
#[path = "test/impl_arena_kind_from_id.rs"]
mod tests;
