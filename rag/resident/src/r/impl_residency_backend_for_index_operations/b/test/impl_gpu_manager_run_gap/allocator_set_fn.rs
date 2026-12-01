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
#[cfg(test)]
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_run_gap::tests::budget_fixture::budgetFixture;
use std::default::Default;
use std::sync::Arc;

pub(crate) fn allocator_set(capacity: u64) -> Arc<AllocatorSet> {
    let mut caps = ArenaCapacities::default();
    caps.set(ArenaKind::IndexSegments, capacity);
    let setFixture = Arc::new(ArenaSet::new(caps));
    let arena = setFixture.ensure(ArenaKind::IndexSegments, &budgetFixture()).unwrap();
    let bookkeeping = Arc::new(Bookkeeping::new(setFixture));
    Arc::new(AllocatorSet::new(bookkeeping, &[(arena, DeviceKind::Gpu)]).unwrap())
}
