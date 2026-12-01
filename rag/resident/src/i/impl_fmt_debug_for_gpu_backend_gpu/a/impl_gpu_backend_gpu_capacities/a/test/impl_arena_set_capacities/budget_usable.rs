use crate::a::budget::Budget;
#[cfg(test)]
use crate::i::impl_fmt_debug_for_gpu_backend_gpu::a::impl_gpu_backend_gpu_capacities::a::impl_arena_set_capacities::tests::budget_arenas::budgetArenas;

#[test]
fn budget_usable() {
    assert_eq!(budgetArenas(100, 30).usable(), 70);
    assert_eq!(budgetArenas(100, 100).usable(), 0);
    assert_eq!(budgetArenas(10, 100).usable(), 0);
}
