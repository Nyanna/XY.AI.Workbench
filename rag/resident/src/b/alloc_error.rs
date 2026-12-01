use crate::a::arena_kind::ArenaKind;
use std::clone::Clone;
use std::cmp::Eq;
use std::cmp::PartialEq;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum AllocError {
    /// Out of space or injected fault. `free` is capacity minus live bytes.
    OutOfSpace { arena: ArenaKind, requested: u64, free: u64 },
    /// The arena has not been created via `ArenaSet::ensure`.
    ArenaNotCreated { arena: ArenaKind },
    /// `len == 0`.
    ZeroLength,
}
