use crate::b::region_error::RegionError::Overflow;
use crate::a::arena_kind::ArenaKind;
use crate::a::arena_offset::ArenaOffset;
use crate::a::generation::Generation;
use crate::b::region_error::RegionError;
use crate::b::region_handle::RegionHandle;
use std::result::Result::Ok;
use std::result::Result;

impl RegionHandle {
    /// Without arena context; only checks `offset + len`.
    pub(crate) fn new(
        arena: ArenaKind,
        offset: ArenaOffset,
        len: u64,
        generation: Generation,
    ) -> Result<RegionHandle, RegionError> {
        offset.checked_add(len).ok_or(Overflow)?;
        Ok(RegionHandle { arena, offset, len, generation })
    }
}
