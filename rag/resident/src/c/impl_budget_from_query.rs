use crate::a::budget::Budget;
use crate::a::budget_error::BudgetError;
use crate::a::mem_info::MemInfo;
use crate::b::memory_query::MemoryQuery;
use crate::a::budget_error::BudgetError::MemoryQueryFailed;
use std::result::Result::Ok;
use std::result::Result;

impl Budget {
    pub(crate) fn from_query(q: &dyn MemoryQuery, generation_reserve: u64) -> Result<Budget, BudgetError> {
        let info = q
            .query()
            .map_err(|reason| MemoryQueryFailed { reason })?;
        Ok(Budget {
            free: info.free,
            total: info.total,
            generation_reserve,
        })
    }
}

#[cfg(test)]
#[path = "test/impl_budget_from_query.rs"]
mod tests;
