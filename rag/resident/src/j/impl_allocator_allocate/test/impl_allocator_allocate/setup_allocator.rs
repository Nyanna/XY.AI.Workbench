use crate::f::allocator::Allocator;
use crate::b::arena::Arena;
use crate::b::arena_capacities::ArenaCapacities;
use crate::a::arena_kind::ArenaKind;
use crate::d::arena_set::ArenaSet;
use crate::e::bookkeeping::Bookkeeping;
use crate::a::budget::Budget;
use crate::a::budget_error::BudgetError;
use crate::j::impl_allocator_allocate::impl_allocator_allocate::tests::cap::CAP;
use crate::a::device_kind::DeviceKind;
use std::clone::Clone;
use std::default::Default;
use std::sync::Arc;
use crate::a::arena_kind::ArenaKind::Staging;
use crate::a::arena_kind::ArenaKind::Weights;
use crate::a::device_kind::DeviceKind::CpuKind;
use crate::a::device_kind::DeviceKind::GpuKind;

pub(crate) fn setupAllocator() -> (Arc<Bookkeeping>, Allocator, Allocator) {
    let mut caps = ArenaCapacities::default();
    caps.set(Weights, CAP);
    caps.set(Staging, 512);
    let set = Arc::new(ArenaSet::new(caps));
    let budget = Budget {
        free: u64::MAX / 2,
        total: u64::MAX / 2,
        generation_reserve: 0,
    };
    let weights = set.ensure(Weights, &budget).unwrap();
    let staging = set.ensure(Staging, &budget).unwrap();
    let bk = Arc::new(Bookkeeping::new(set));
    let a = Allocator::new(weights, GpuKind, Arc::clone(&bk));
    let b = Allocator::new(staging, CpuKind, Arc::clone(&bk));
    (bk, a, b)
}
