use crate::f::allocator::Allocator;
use crate::b::arena::Arena;
use crate::b::arena_capacities::ArenaCapacities;
use crate::a::arena_kind::ArenaKind;
use crate::d::arena_set::ArenaSet;
use crate::e::bookkeeping::Bookkeeping;
use crate::a::budget::Budget;
use crate::a::budget_error::BudgetError;
use crate::a::device_kind::DeviceKind;
use crate::a::host_root_slot::HostRootSlot;
use crate::q::impl_gpu_subengine_attach_index::a::impl_gpu_subengine_index_shared::a::impl_index_shared_new::a::impl_table_swap_new::tests::null_sink_launch::NullSinkLaunch;
use crate::a::root_slot::RootSlot;
use crate::c::table_sink::TableSink;
use crate::g::table_swap::TableSwap;
use std::default::Default;
use std::sync::Arc;
use crate::a::arena_kind::ArenaKind::IndexSegments;
use crate::a::device_kind::DeviceKind::GpuKind;

pub(crate) fn make_swap() -> Arc<TableSwap> {
    let mut caps = ArenaCapacities::default();
    caps.set(IndexSegments, 1 << 16);
    let set = Arc::new(ArenaSet::new(caps));
    let budget = Budget {
        free: u64::MAX / 2,
        total: u64::MAX / 2,
        generation_reserve: 0,
    };
    let arena = set.ensure(IndexSegments, &budget).unwrap();
    let bookkeeping = Arc::new(Bookkeeping::new(set));
    let alloc = Arc::new(Allocator::new(arena, GpuKind, bookkeeping));
    Arc::new(
        TableSwap::new(
            alloc,
            Arc::new(NullSinkLaunch) as Arc<dyn TableSink>,
            Arc::new(HostRootSlot::new()) as Arc<dyn RootSlot>,
        ),
    )
}
