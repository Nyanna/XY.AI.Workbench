use crate::a::budget::Budget;

pub(crate) fn budgetArenas(free: u64, reserve: u64) -> Budget {
    Budget {
        free,
        total: free.saturating_mul(2),
        generation_reserve: reserve,
    }
}
