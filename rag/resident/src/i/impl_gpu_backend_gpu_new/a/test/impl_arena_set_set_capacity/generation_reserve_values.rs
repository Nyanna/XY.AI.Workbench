use crate::b::arena_capacities::ArenaCapacities;
use crate::i::impl_gpu_backend_gpu_new::a::impl_arena_set_set_capacity::tests::caps_arenas::capsArenas;

#[test]
fn generation_reserve_values() {
    let c = capsArenas(0, 900, 0, 0, 0, 0);
    assert_eq!(c.generation_reserve(0), 0);
    assert_eq!(c.generation_reserve(1), 0);
    assert_eq!(c.generation_reserve(3), 600);
    assert_eq!(c.generation_reserve(2), 450);
    assert_eq!(capsArenas(0, 10, 0, 0, 0, 0).generation_reserve(3), 7);
    assert_eq!(
        capsArenas(0, u64::MAX, 0, 0, 0, 0).generation_reserve(u32::MAX) <= u64::MAX, true
    );
    for g in 0..20 {
        assert!(c.generation_reserve(g) <= 900);
    }
}
