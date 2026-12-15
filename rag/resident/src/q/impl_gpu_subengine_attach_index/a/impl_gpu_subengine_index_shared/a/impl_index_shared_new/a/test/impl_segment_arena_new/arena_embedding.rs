use crate::f::allocator::Allocator;
use crate::b::arena::Arena;
use crate::b::arena_capacities::ArenaCapacities;
use crate::a::arena_kind::ArenaKind;
use crate::d::arena_set::ArenaSet;
use crate::e::bookkeeping::Bookkeeping;
use crate::a::budget::Budget;
use crate::a::budget_error::BudgetError;
use crate::a::device_kind::DeviceKind;
use crate::g::segment_arena::SegmentArena;
use crate::a::segment_arena_config::SegmentArenaConfig;
use crate::d::segment_arena_error::SegmentArenaError;
use std::default::Default;
use std::sync::Arc;
use crate::a::arena_kind::ArenaKind::IndexSegments;
use crate::a::device_kind::DeviceKind::GpuKind;

pub(crate) fn arenaEmbedding(capacity: u64) -> SegmentArena<Arc<Allocator>> {
    let mut caps = ArenaCapacities::default();
    caps.set(IndexSegments, capacity);
    let set = Arc::new(ArenaSet::new(caps));
    let budget = Budget {
        free: u64::MAX / 2,
        total: u64::MAX / 2,
        generation_reserve: 0,
    };
    let seg = set.ensure(IndexSegments, &budget).unwrap();
    let bk = Arc::new(Bookkeeping::new(set));
    let alloc = Arc::new(Allocator::new(seg, GpuKind, bk));
    let configEmbedding = SegmentArenaConfig {
        reserve_bp: 0,
        ..SegmentArenaConfig::default()
    };
    SegmentArena::new(alloc, configEmbedding).unwrap()
}
