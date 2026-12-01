use crate::f::allocator::Allocator;
use crate::b::arena::Arena;
use crate::b::arena_capacities::ArenaCapacities;
use crate::a::arena_kind::ArenaKind;
use crate::d::arena_set::ArenaSet;
use crate::e::bookkeeping::Bookkeeping;
use crate::a::budget::Budget;
use crate::a::budget_error::BudgetError;
use crate::a::device_kind::DeviceKind;
use std::clone::Clone;
use std::default::Default;
use std::sync::Arc;

pub(crate) fn allocators(capacity: u64) -> (Arc<Allocator>, Arc<Allocator>) {
    let mut caps = ArenaCapacities::default();
    caps.set(ArenaKind::IndexSegments, capacity);
    caps.set(ArenaKind::Staging, 4096);
    let set = Arc::new(ArenaSet::new(caps));
    let budget = Budget {
        free: u64::MAX / 2,
        total: u64::MAX / 2,
        generation_reserve: 0,
    };
    let seg = set.ensure(ArenaKind::IndexSegments, &budget).unwrap();
    let tbl = set.ensure(ArenaKind::Staging, &budget).unwrap();
    let bk = Arc::new(Bookkeeping::new(set));
    (
        Arc::new(Allocator::new(seg, DeviceKind::Gpu, Arc::clone(&bk))),
        Arc::new(Allocator::new(tbl, DeviceKind::Cpu, bk)),
    )
}
