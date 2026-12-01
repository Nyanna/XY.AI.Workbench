use crate::b::arena_capacities::ArenaCapacities;
use crate::a::budget_error::BudgetError;
#[cfg(test)]
use crate::i::impl_fmt_debug_for_gpu_backend_gpu::a::impl_gpu_backend_gpu_capacities::a::impl_arena_set_capacities::tests::caps_arenas::capsArenas;
use crate::e::fit_check_cow::fit_check_cow;
use std::result::Result::Err;

#[test]
fn cow_extra_is_added() {
    let c = capsArenas(10, 20, 0, 0, 0, 0);
    assert!(crate::e::fit_check_cow::fit_check_cow(& c, 5, 35, 0).is_ok());
    assert_eq!(
        crate::e::fit_check_cow::fit_check_cow(& c, 6, 35, 0), Err(BudgetError::DoesNotFit { requested :
        36, usable : 35 })
    );
    assert_eq!(
        crate::e::fit_check_cow::fit_check_cow(& c, u64::MAX, 100, 10), Err(BudgetError::DoesNotFit {
        requested : u64::MAX, usable : 90 })
    );
}
