use crate::b::arena::Arena;
use crate::a::arena_kind::ArenaKind;
use crate::a::generation::Generation;
use crate::b::region_error::RegionError;
use crate::b::region_handle::RegionHandle;
use crate::g::impl_gpu_backend_backend_for_cuda_backend::a::impl_region_handle_end::tests::arena_region::arenaRegion;
use std::result::Result::Err;
use std::result::Result::Ok;
use crate::a::arena_kind::ArenaKind::Staging;
use crate::a::arena_kind::ArenaKind::Weights;

#[test]
fn check_in_order() {
    let a = arenaRegion(Weights, 100);
    let h = RegionHandle::new(Weights, 90, 20, Generation(1)).unwrap();
    assert_eq!(
        h.check_in(&a),
        Err(RegionError::OutOfBounds { offset: 90, len: 20, capacity: 100 })
    );
    let other = arenaRegion(Staging, 10);
    assert_eq!(
        h.check_in(&other),
        Err(RegionError::ArenaMismatch {
            handle: ArenaKind::Weights,
            arena: ArenaKind::Staging
        })
    );
    let ok = RegionHandle::new(Weights, 0, 100, Generation(9)).unwrap();
    assert_eq!(ok.check_in(&a), Ok(()));
}
