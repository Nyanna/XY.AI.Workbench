use crate::g::allocator_set::AllocatorSet;
use crate::b::arena_buf::ArenaBuf;
use crate::a::arena_kind::ArenaKind;
use crate::e::bookkeeping::Bookkeeping;
use std::collections::HashMap;
use std::sync::Arc;

pub(crate) struct InnerCpu {
    pub(crate) bookkeeping: Arc<Bookkeeping>,
    pub(crate) allocators: AllocatorSet,
    pub(crate) buffers: HashMap<ArenaKind, ArenaBuf>,
    pub(crate) generation_reserve: u64,
}
