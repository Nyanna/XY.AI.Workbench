use crate::a::budget::Budget;

pub(crate) fn budgetFixture() -> Budget {
    Budget {
        free: u64::MAX / 2,
        total: u64::MAX / 2,
        generation_reserve: 0,
    }
}
