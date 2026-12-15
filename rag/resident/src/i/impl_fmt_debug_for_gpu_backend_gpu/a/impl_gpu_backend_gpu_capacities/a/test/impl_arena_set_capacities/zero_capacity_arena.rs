use crate::b::arena::Arena;
use crate::b::arena_capacities::ArenaCapacities;
use crate::a::arena_kind::ArenaKind;
use crate::d::arena_set::ArenaSet;
use crate::a::budget::Budget;
use crate::a::budget_error::BudgetError;
use crate::i::impl_fmt_debug_for_gpu_backend_gpu::a::impl_gpu_backend_gpu_capacities::a::impl_arena_set_capacities::tests::budget_arenas::budgetArenas;
use std::default::Default;
use crate::a::arena_kind::ArenaKind::Workspace;

#[test]
fn zero_capacity_arena() {
    let set = ArenaSet::new(ArenaCapacities::default());
    let a = set.ensure(Workspace, &budgetArenas(0, 0)).unwrap();
    assert_eq!(a.capacity, 0);
    assert!(a.contains(0, 0));
}
