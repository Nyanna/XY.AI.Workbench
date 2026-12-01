use crate::b::arena::Arena;
use crate::b::arena_capacities::ArenaCapacities;
use crate::a::arena_kind::ArenaKind;
use crate::d::arena_set::ArenaSet;
use crate::a::budget::Budget;
use crate::a::budget_error::BudgetError;
#[cfg(test)]
use crate::i::impl_fmt_debug_for_gpu_backend_gpu::a::impl_gpu_backend_gpu_capacities::a::impl_arena_set_capacities::tests::budget_arenas::budgetArenas;
#[cfg(test)]
use crate::i::impl_fmt_debug_for_gpu_backend_gpu::a::impl_gpu_backend_gpu_capacities::a::impl_arena_set_capacities::tests::caps_arenas::capsArenas;

#[test]
fn host_arenas_skip_budget() {
    let set = ArenaSet::new(capsArenas(0, 0, 0, 1 << 40, 0, 1 << 41));
    let b = budgetArenas(0, 0);
    assert_eq!(set.ensure(ArenaKind::Staging, & b).unwrap().capacity, 1 << 40);
    assert_eq!(set.ensure(ArenaKind::MappedHost, & b).unwrap().capacity, 1 << 41);
}
