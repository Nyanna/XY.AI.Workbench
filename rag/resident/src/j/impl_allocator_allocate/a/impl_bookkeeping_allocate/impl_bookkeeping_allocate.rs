use crate::b::alloc_error::AllocError;
use crate::b::arena::Arena;
use crate::a::arena_kind::ArenaKind;
use crate::d::arena_set::ArenaSet;
use crate::b::arena_state::ArenaState;
use crate::e::bookkeeping::Bookkeeping;
use crate::a::generation::Generation;
use crate::b::region_error::RegionError;
use crate::b::region_handle::RegionHandle;
use crate::b::alloc_error::AllocError::ArenaNotCreated;
use crate::b::alloc_error::AllocError::OutOfSpace;
use crate::b::alloc_error::AllocError::ZeroLength;
use log::debug;
use std::mem::drop;
use std::option::Option::None;
use std::option::Option::Some;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;

impl Bookkeeping {
    pub(crate) fn allocate(
        &self,
        arena: ArenaKind,
        len: u64,
    ) -> Result<RegionHandle, AllocError> {
        let capacity = match self.arenas.get(arena) {
            Some(a) => a.capacity,
            None => {
                return Err(ArenaNotCreated {
                    arena,
                });
            }
        };
        if len == 0 {
            return Err(ZeroLength);
        }
        let mut guard = self.lock();
        let st = guard.entry(arena).or_default();
        let free = capacity.saturating_sub(st.live_bytes);
        if st.inject > 0 {
            st.inject -= 1;
            return Err(OutOfSpace {
                arena,
                requested: len,
                free,
            });
        }
        let offset = match st.find_first_fit(capacity, len) {
            Some(o) => o,
            None => {
                return Err(OutOfSpace {
                    arena,
                    requested: len,
                    free,
                });
            }
        };
        let generation = match st.last_gen.get(&(offset, len)) {
            Some(g) => g.next().unwrap_or(Generation::INITIAL),
            None => Generation::INITIAL,
        };
        let handle = match RegionHandle::new(arena, offset, len, generation) {
            Ok(handle) => handle,
            Err(_) => {
                return Err(OutOfSpace {
                    arena,
                    requested: len,
                    free,
                });
            }
        };
        st.last_gen.insert((offset, len), generation);
        st.live.insert(offset, (len, generation));
        st.live_bytes += len;
        drop(guard);
        debug!("allocated arena={arena:?} offset={offset} len={len}");
        Ok(handle)
    }
}

#[cfg(test)]
#[path = "test/impl_bookkeeping_allocate.rs"]
mod tests;
