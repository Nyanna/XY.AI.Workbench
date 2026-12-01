use crate::b::arena::Arena;
use crate::a::arena_offset::ArenaOffset;

impl Arena {
    /// `off + len <= capacity`, overflow-safe.
    pub(crate) fn contains(&self, off: ArenaOffset, len: u64) -> bool {
        off.checked_add(len).is_some_and(|end| end <= self.capacity)
    }
}

#[cfg(test)]
#[path = "test/impl_arena_contains.rs"]
mod tests;
