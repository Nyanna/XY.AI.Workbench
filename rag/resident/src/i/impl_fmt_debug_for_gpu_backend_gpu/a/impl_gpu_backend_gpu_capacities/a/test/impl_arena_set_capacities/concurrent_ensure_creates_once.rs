use crate::b::arena::Arena;
use crate::b::arena_capacities::ArenaCapacities;
use crate::a::arena_kind::ArenaKind;
use crate::d::arena_set::ArenaSet;
use crate::a::budget::Budget;
use crate::a::budget_error::BudgetError;
use crate::i::impl_fmt_debug_for_gpu_backend_gpu::a::impl_gpu_backend_gpu_capacities::a::impl_arena_set_capacities::tests::budget_arenas::budgetArenas;
use crate::i::impl_fmt_debug_for_gpu_backend_gpu::a::impl_gpu_backend_gpu_capacities::a::impl_arena_set_capacities::tests::caps_arenas::capsArenas;
use std::clone::Clone;
use std::iter::IntoIterator;
use std::iter::Iterator;
use std::sync::Arc;
use std::vec::Vec;
use crate::a::arena_kind::ArenaKind::Workspace;
use std::thread::spawn;

#[test]
fn concurrent_ensure_creates_once() {
    let set = Arc::new(ArenaSet::new(capsArenas(0, 0, 64, 0, 0, 0)));
    let handles: Vec<_> = (0..8)
        .map(|i| {
            let set = Arc::clone(&set);
            spawn(move || {
                set.ensure(Workspace, &budgetArenas(1000, 0)).unwrap();
                set.set_capacity(Workspace, 100 + i);
                set.ensure(Workspace, &budgetArenas(0, 0)).unwrap()
            })
        })
        .collect();
    let results: Vec<Arena> = handles.into_iter().map(|h| h.join().unwrap()).collect();
    assert!(results.iter().all(| a | a.capacity == 64));
}
