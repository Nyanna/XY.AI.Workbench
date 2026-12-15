use crate::b::arena::Arena;
use crate::a::arena_kind::ArenaKind;
use crate::a::generation::Generation;
use crate::b::region_error::RegionError;
use crate::b::region_handle::RegionHandle;
use crate::g::impl_gpu_backend_backend_for_cuda_backend::a::impl_region_handle_end::tests::arena_region::arenaRegion;
use std::result::Result::Err;
use crate::a::arena_kind::ArenaKind::Staging;
use crate::a::arena_kind::ArenaKind::Workspace;

#[test]
fn new_in_checks() {
    let a = arenaRegion(Workspace, 100);
    let g = Generation(3);
    let h = RegionHandle::new_in(&a, 40, 60, g).unwrap();
    assert_eq!(h.arena(), ArenaKind::Workspace);
    assert_eq!((h.offset(), h.len(), h.end()), (40, 60, 100));
    assert_eq!(h.generation(), g);
    assert_eq!(
        RegionHandle::new_in(&a, 41, 60, g),
        Err(RegionError::OutOfBounds { offset: 41, len: 60, capacity: 100 })
    );
    assert_eq!(RegionHandle::new_in(&a, u64::MAX, 2, g), Err(RegionError::Overflow));
    let z = arenaRegion(Staging, 0);
    assert!(RegionHandle::new_in(&z, 0, 0, g).is_ok());
}
