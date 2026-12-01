use crate::b::arena_capacities::ArenaCapacities;
#[cfg(test)]
use crate::i::impl_fmt_debug_for_gpu_backend_gpu::a::impl_gpu_backend_gpu_capacities::a::impl_arena_set_capacities::tests::caps_arenas::capsArenas;

#[test]
fn device_need_ignores_host_and_saturates() {
    assert_eq!(capsArenas(1, 2, 3, 100, 4, 200).device_need(), 10);
    assert_eq!(capsArenas(u64::MAX, 1, 1, 0, 1, 0).device_need(), u64::MAX);
    assert_eq!(
        capsArenas(u64::MAX, u64::MAX, u64::MAX, 0, u64::MAX, 0).device_need(), u64::MAX
    );
}
