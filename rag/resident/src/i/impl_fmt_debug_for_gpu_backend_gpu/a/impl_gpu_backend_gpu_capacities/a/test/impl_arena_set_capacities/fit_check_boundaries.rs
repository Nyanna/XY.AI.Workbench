use crate::b::arena_capacities::ArenaCapacities;
use crate::a::budget_error::BudgetError;
#[cfg(test)]
use crate::i::impl_fmt_debug_for_gpu_backend_gpu::a::impl_gpu_backend_gpu_capacities::a::impl_arena_set_capacities::tests::caps_arenas::capsArenas;
use crate::e::fit_check::fit_check;
use std::result::Result::Err;

#[test]
fn fit_check_boundaries() {
    let c = capsArenas(10, 20, 30, 999, 40, 999);
    assert!(fit_check(& c, 600, 500).is_ok());
    assert!(fit_check(& c, 100, 0).is_ok());
    assert_eq!(
        fit_check(& c, 99, 0), Err(BudgetError::DoesNotFit { requested : 100, usable : 99
        })
    );
    assert_eq!(
        fit_check(& c, 100, 1), Err(BudgetError::DoesNotFit { requested : 100, usable :
        99 })
    );
}
