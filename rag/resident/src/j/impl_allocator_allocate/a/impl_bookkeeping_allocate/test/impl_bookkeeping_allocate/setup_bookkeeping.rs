use crate::b::arena::Arena;
use crate::b::arena_capacities::ArenaCapacities;
use crate::a::arena_kind::ArenaKind;
use crate::d::arena_set::ArenaSet;
use crate::e::bookkeeping::Bookkeeping;
use crate::a::budget::Budget;
use crate::a::budget_error::BudgetError;
use std::default::Default;
use std::sync::Arc;
use crate::a::arena_kind::ArenaKind::Staging;
use crate::a::arena_kind::ArenaKind::Weights;

pub(crate) fn setupBookkeeping(cap: u64) -> Bookkeeping {
    let mut caps = ArenaCapacities::default();
    caps.set(Weights, cap);
    caps.set(Staging, cap);
    let set = Arc::new(ArenaSet::new(caps));
    let budget = Budget {
        free: u64::MAX / 2,
        total: u64::MAX / 2,
        generation_reserve: 0,
    };
    set.ensure(Weights, &budget).unwrap();
    set.ensure(Staging, &budget).unwrap();
    Bookkeeping::new(set)
}
