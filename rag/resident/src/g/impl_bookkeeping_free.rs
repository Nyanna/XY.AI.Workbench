use crate::a::arena_kind::ArenaKind;
use crate::b::arena_state::ArenaState;
use crate::e::bookkeeping::Bookkeeping;
use crate::b::free_error::FreeError;
use crate::a::generation::Generation;
use crate::b::region_handle::RegionHandle;
use log::debug;
use std::cmp::PartialEq;
use std::mem::drop;
use std::option::Option::Some;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use crate::b::free_error::FreeError::AlreadyFreed;
use crate::b::free_error::FreeError::ForeignArena;
use crate::b::free_error::FreeError::Mismatch;
use crate::b::free_error::FreeError::UnknownRegion;

impl Bookkeeping {
    pub(crate) fn free(
        &self,
        arena: ArenaKind,
        region: &RegionHandle,
    ) -> Result<(), FreeError> {
        if region.arena() != arena {
            return Err(ForeignArena {
                expected: arena,
                found: region.arena(),
            });
        }
        let mut guard = self.lock();
        let st = guard.get_mut(&arena).ok_or(UnknownRegion)?;
        let live_at = st.live.get(&region.offset()).copied();
        if let Some((len, generation)) = live_at {
            if len == region.len() {
                if generation != region.generation() {
                    return Err(Mismatch);
                }
                st.remove(region);
                drop(guard);
                debug!(
                    "freed arena={arena:?} offset={} len={}", region.offset(), region
                    .len()
                );
                return Ok(());
            }
        }
        if let Some(&last) = st.last_gen.get(&(region.offset(), region.len())) {
            return if last == region.generation() {
                Err(AlreadyFreed)
            } else {
                Err(Mismatch)
            };
        }
        if live_at.is_some() {
            return Err(Mismatch);
        }
        Err(UnknownRegion)
    }
}
