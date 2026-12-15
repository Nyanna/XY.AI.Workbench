use crate::b::arena::Arena;
use crate::b::arena_capacities::ArenaCapacities;
use crate::a::arena_kind::ArenaKind;
use crate::d::arena_set::ArenaSet;
use crate::a::budget::Budget;
use crate::a::budget_error::BudgetError;
use crate::c::state_arenas::StateArenas;
use std::option::Option::Some;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use crate::a::budget_error::BudgetError::DoesNotFit;

impl ArenaSet {
    /// Returns the arena, creating it on first call. Device arenas must fit
    /// `budget.usable()`; host arenas are not checked. Nothing is created on error.
    pub(crate) fn ensure(&self, k: ArenaKind, budget: &Budget) -> Result<Arena, BudgetError> {
        let mut st = self.lock();
        if let Some(a) = st.arenas[k.slot()] {
            return Ok(a);
        }
        let capacity = st.caps.get(k);
        if k.is_device() {
            let usable = budget.usable();
            if capacity > usable {
                return Err(DoesNotFit {
                    requested: capacity,
                    usable,
                });
            }
        }
        let arena = Arena { kind: k, capacity };
        st.arenas[k.slot()] = Some(arena);
        Ok(arena)
    }
}
