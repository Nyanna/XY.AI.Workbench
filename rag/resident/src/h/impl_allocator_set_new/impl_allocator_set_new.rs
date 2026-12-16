use crate::b::allocator_set_error::AllocatorSetError::DuplicateArena;
use crate::f::allocator::Allocator;
use crate::g::allocator_set::AllocatorSet;
use crate::b::allocator_set_error::AllocatorSetError;
use crate::b::arena::Arena;
use crate::a::arena_kind::ArenaKind;
use crate::e::bookkeeping::Bookkeeping;
use crate::a::device_kind::DeviceKind;
use std::clone::Clone;
use std::collections::HashMap;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::sync::Arc;

impl AllocatorSet {
    pub(crate) fn new(
        bookkeeping: Arc<Bookkeeping>,
        arenas: &[(Arena, DeviceKind)],
    ) -> Result<AllocatorSet, AllocatorSetError> {
        let mut allocators = HashMap::with_capacity(arenas.len());
        for (arena, device) in arenas {
            if allocators.contains_key(&arena.kind) {
                return Err(DuplicateArena(arena.kind));
            }
            allocators
                .insert(
                    arena.kind,
                    Arc::new(Allocator::new(*arena, *device, Arc::clone(&bookkeeping))),
                );
        }
        Ok(AllocatorSet { allocators })
    }
}
