use crate::a::budget::Budget;
use crate::i::impl_gpu_backend_gpu_new::a::impl_arena_set_set_capacity::tests::budget_arenas::budgetArenas;

#[test]
fn budget_usable() {
    assert_eq!(budgetArenas(100, 30).usable(), 70);
    assert_eq!(budgetArenas(100, 100).usable(), 0);
    assert_eq!(budgetArenas(10, 100).usable(), 0);
}
