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
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::impl_index_sync_new::a::impl_gpu_manager_communication_slot::a::impl_gpu_manager_segment_directory::tests::budget_fixture::budgetFixture;
use std::default::Default;
use std::sync::Arc;
use crate::a::arena_kind::ArenaKind::IndexSegments;
use crate::a::device_kind::DeviceKind::GpuKind;

pub(crate) fn allocator_set(capacity: u64) -> Arc<AllocatorSet> {
    let mut caps = ArenaCapacities::default();
    caps.set(IndexSegments, capacity);
    let setFixture = Arc::new(ArenaSet::new(caps));
    let arena = setFixture.ensure(IndexSegments, &budgetFixture()).unwrap();
    let bookkeeping = Arc::new(Bookkeeping::new(setFixture));
    Arc::new(AllocatorSet::new(bookkeeping, &[(arena, GpuKind)]).unwrap())
}
