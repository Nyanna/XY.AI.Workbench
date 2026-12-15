use crate::b::arena::Arena;
use crate::b::arena_capacities::ArenaCapacities;
use crate::a::arena_kind::ArenaKind;
use crate::d::arena_set::ArenaSet;
use crate::a::budget::Budget;
use crate::a::budget_error::BudgetError;
use crate::i::impl_gpu_backend_gpu_new::a::impl_arena_set_set_capacity::tests::budget_arenas::budgetArenas;
use crate::i::impl_gpu_backend_gpu_new::a::impl_arena_set_set_capacity::tests::caps_arenas::capsArenas;
use std::option::Option::None;
use std::result::Result::Err;

#[test]
fn device_budget_check_and_retry() {
    let set = ArenaSet::new(capsArenas(0, 100, 0, 0, 0, 0));
    let b = budgetArenas(100, 40);
    assert_eq!(
        set.ensure(ArenaKind::IndexSegments, & b), Err(BudgetError::DoesNotFit {
        requested : 100, usable : 60 })
    );
    assert_eq!(set.get(ArenaKind::IndexSegments), None);
    set.set_capacity(IndexSegments, 60);
    let a = set.ensure(IndexSegments, &b).unwrap();
    assert_eq!(a.capacity, 60);
}
