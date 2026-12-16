use crate::b::arena::Arena;
use crate::a::arena_kind::ArenaKind;
use crate::d::staging_error::StagingError;
use crate::g::staging_ring::StagingRing;
use std::cmp::PartialEq;
use std::convert::TryFrom;
use std::result::Result::Err;
use std::result::Result;

impl StagingRing {
    pub(crate) fn from_arena(
        arena: &Arena,
        slot_count: usize,
    ) -> Result<StagingRing, StagingError> {
        if arena.kind != ArenaKind::Staging || slot_count == 0 {
            return Err(StagingError::InvalidConfig);
        }
        let size = arena.capacity / slot_count as u64;
        let size = usize::try_from(size).map_err(|_| StagingError::InvalidConfig)?;
        StagingRing::new(slot_count, size)
    }
}
