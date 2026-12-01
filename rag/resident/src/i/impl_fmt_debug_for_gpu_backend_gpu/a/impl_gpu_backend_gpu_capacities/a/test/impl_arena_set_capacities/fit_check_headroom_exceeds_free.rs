use crate::b::arena_capacities::ArenaCapacities;
use crate::a::budget_error::BudgetError;
#[cfg(test)]
use crate::i::impl_fmt_debug_for_gpu_backend_gpu::a::impl_gpu_backend_gpu_capacities::a::impl_arena_set_capacities::tests::caps_arenas::capsArenas;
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
