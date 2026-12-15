use crate::a::access_error::AccessError;
use crate::c::access_region::AccessRegion;
use crate::b::doorbell::Doorbell;
use crate::c::doorbell_error::DoorbellError;
use crate::c::gap::Gap;
use crate::d::gap_guard::GapGuard;
use crate::a::kernel_mode::KernelMode;
use crate::b::mutation_error::MutationError;
use crate::f::impl_gap_guard_write_in_place::tests::doorbell_with_gap::doorbell_with_gap;
use crate::f::impl_gap_guard_write_in_place::tests::mock_region::mock_region;
use std::mem::drop;
use std::result::Result::Err;
use std::result::Result::Ok;
use crate::a::kernel_mode::KernelMode::Batch;

#[test]
fn write_in_place_effects_and_errors() {
    let mut db = doorbell_with_gap(1, 0);
    let gap = db.poll().unwrap().unwrap();
    let guard = GapGuard::enter(&gap, Batch);
    let region = mock_region(16);
    guard.write_in_place(&region, 4, &[1, 2, 3]).unwrap();
    let mut buf = [0u8; 3];
    region.read(4, &mut buf).unwrap();
    assert_eq!(buf, [1, 2, 3]);
    assert!(
        matches!(guard.write_in_place(& region, 15, & [1, 2]),
        Err(MutationError::Access(AccessError::OutOfBounds { .. })))
    );
    assert_eq!(guard.write_in_place(& region, 1000, & []), Ok(()));
    drop(guard);
    gap.close();
}
