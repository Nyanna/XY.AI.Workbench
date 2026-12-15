use crate::b::arena_capacities::ArenaCapacities;
use crate::a::arena_kind::ArenaKind;
use crate::b::backend_error_memory::BackendErrorMemory;
use crate::i::cpu_backend::CpuBackend;
use std::default::Default;
use crate::a::arena_kind::ArenaKind::Weights;

#[test]
fn huge_capacity_fails_without_abort() {
    let mut c = ArenaCapacities::default();
    c.set(Weights, u64::MAX);
    assert_eq!(
        CpuBackend::new(c, 1).unwrap_err(), BackendErrorMemory::OutOfMemory { arena :
        ArenaKind::Weights, requested : u64::MAX, free : 0, }
    );
}
