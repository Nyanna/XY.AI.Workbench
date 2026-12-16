use crate::b::region_error::RegionError::OutOfBounds;
use crate::b::region_error::RegionError::Overflow;
use crate::b::arena::Arena;
use crate::a::arena_kind::ArenaKind;
use crate::a::arena_offset::ArenaOffset;
use crate::a::generation::Generation;
use crate::b::region_error::RegionError;
use crate::b::region_handle::RegionHandle;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;

impl RegionHandle {
    /// Like `new`, additionally validated against the arena.
    pub(crate) fn new_in(
        arena: &Arena,
        offset: ArenaOffset,
        len: u64,
        generation: Generation,
    ) -> Result<RegionHandle, RegionError> {
        offset.checked_add(len).ok_or(Overflow)?;
        if !arena.contains(offset, len) {
            return Err(OutOfBounds {
                offset,
                len,
                capacity: arena.capacity,
            });
        }
        Ok(RegionHandle { arena: arena.kind, offset, len, generation })
    }
}
