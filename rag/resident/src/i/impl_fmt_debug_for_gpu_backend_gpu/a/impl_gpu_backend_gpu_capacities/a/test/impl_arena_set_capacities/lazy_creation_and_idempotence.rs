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
use std::cmp::PartialEq;
use std::option::Option::None;
use std::option::Option::Some;

#[test]
fn lazy_creation_and_idempotence() {
    let set = ArenaSet::new(capsArenas(10, 20, 0, 5, 0, 0));
    assert_eq!(set.get(ArenaKind::Weights), None);
    let b = budgetArenas(1000, 0);
    let a = set.ensure(ArenaKind::Weights, &b).unwrap();
    assert_eq!(a, Arena { kind : ArenaKind::Weights, capacity : 10 });
    for k in ArenaKind::ALL {
        assert_eq!(set.get(k).is_some(), k == ArenaKind::Weights);
    }
    set.set_capacity(ArenaKind::Weights, 500);
    assert_eq!(set.capacities().get(ArenaKind::Weights), 500);
    let tight = budgetArenas(0, 0);
    assert_eq!(set.ensure(ArenaKind::Weights, & tight).unwrap(), a);
    assert_eq!(set.get(ArenaKind::Weights), Some(a));
}
