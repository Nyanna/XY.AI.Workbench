use crate::b::region_error::RegionError::ArenaMismatch;
use crate::b::region_error::RegionError::OutOfBounds;
use crate::b::arena::Arena;
use crate::a::arena_kind::ArenaKind;
use crate::b::region_error::RegionError;
use crate::b::region_handle::RegionHandle;
use std::cmp::PartialEq;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;

impl RegionHandle {
    /// Checks kind and bounds against an arena; generation is ignored.
    pub(crate) fn check_in(&self, arena: &Arena) -> Result<(), RegionError> {
        if arena.kind != self.arena {
            return Err(ArenaMismatch {
                handle: self.arena,
                arena: arena.kind,
            });
        }
        if !arena.contains(self.offset, self.len) {
            return Err(OutOfBounds {
                offset: self.offset,
                len: self.len,
                capacity: arena.capacity,
            });
        }
        Ok(())
    }
}
