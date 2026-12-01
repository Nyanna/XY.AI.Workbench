use crate::c::access_region::AccessRegion;
use crate::g::allocator_set::AllocatorSet;
use crate::b::arena::Arena;
use crate::a::arena_kind::ArenaKind;
use crate::e::bookkeeping::Bookkeeping;
use std::collections::HashMap;
use std::sync::Arc;

/// Result of a successful reservation; lives as long as the arenas.
pub(crate) struct ReservedVram {
    pub(crate) regions: HashMap<ArenaKind, AccessRegion>,
    pub(crate) bookkeeping: Arc<Bookkeeping>,
    pub(crate) allocators: Arc<AllocatorSet>,
    pub(crate) weights: Arena,
}
