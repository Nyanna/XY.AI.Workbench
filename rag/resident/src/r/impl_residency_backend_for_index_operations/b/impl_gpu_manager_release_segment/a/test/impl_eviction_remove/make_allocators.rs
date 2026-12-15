use crate::g::allocator_set::AllocatorSet;
use crate::b::allocator_set_error::AllocatorSetError;
use crate::b::arena::Arena;
use crate::b::arena_capacities::ArenaCapacities;
use crate::a::arena_kind::ArenaKind;
use crate::d::arena_set::ArenaSet;
use crate::e::bookkeeping::Bookkeeping;
use crate::a::budget::Budget;
use crate::a::budget_error::BudgetError;
use crate::a::device_kind::DeviceKind;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::budget_eviction::budgetEviction;
use std::default::Default;
use std::sync::Arc;
use crate::a::arena_kind::ArenaKind::IndexSegments;
use crate::a::device_kind::DeviceKind::GpuKind;

pub(crate) fn make_allocators(capacity: u64) -> Arc<AllocatorSet> {
    let mut caps = ArenaCapacities::default();
    caps.set(IndexSegments, capacity);
    let set = Arc::new(ArenaSet::new(caps));
    let arena = set.ensure(IndexSegments, &budgetEviction()).unwrap();
    let bookkeeping = Arc::new(Bookkeeping::new(set));
    Arc::new(AllocatorSet::new(bookkeeping, &[(arena, GpuKind)]).unwrap())
}
