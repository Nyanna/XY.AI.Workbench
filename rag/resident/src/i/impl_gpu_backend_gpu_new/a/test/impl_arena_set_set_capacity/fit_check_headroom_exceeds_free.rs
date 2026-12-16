use crate::b::arena_capacities::ArenaCapacities;
use crate::a::budget_error::BudgetError;
use crate::i::impl_gpu_backend_gpu_new::a::impl_arena_set_set_capacity::tests::caps_arenas::capsArenas;
use crate::e::fit_check::fit_check;
use std::default::Default;
use std::result::Result::Err;

#[test]
fn fit_check_headroom_exceeds_free() {
    assert!(fit_check(& ArenaCapacities::default(), 10, 20).is_ok());
    assert_eq!(
        fit_check(& capsArenas(1, 0, 0, 0, 0, 0), 10, 20), Err(BudgetError::DoesNotFit {
        requested : 1, usable : 0 })
    );
}
