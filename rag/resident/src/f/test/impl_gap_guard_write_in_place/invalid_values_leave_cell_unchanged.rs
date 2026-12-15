use crate::b::doorbell::Doorbell;
use crate::c::doorbell_error::DoorbellError;
use crate::c::gap::Gap;
use crate::d::gap_guard::GapGuard;
use crate::a::kernel_mode::KernelMode;
use crate::a::level::LevelLevel;
use crate::b::mutation_error::MutationError;
use crate::b::ptr_cell::PtrCell;
use crate::f::impl_gap_guard_write_in_place::tests::doorbell_with_gap::doorbell_with_gap;
use std::mem::drop;
use std::result::Result::Err;
use crate::a::kernel_mode::KernelMode::Persistent;
use crate::a::level::LevelLevel::Segment;

#[test]
fn invalid_values_leave_cell_unchanged() {
    let mut db = doorbell_with_gap(1, 0);
    let gap = db.poll().unwrap().unwrap();
    let guard = GapGuard::enter(&gap, Persistent);
    let cell = PtrCell::new_local(Segment, 0x1000);
    assert_eq!(guard.swap_ptr(& cell, 0), Err(MutationError::NullPointer));
    assert_eq!(
        guard.swap_ptr(& cell, 0x1004), Err(MutationError::Misaligned { value : 0x1004 })
    );
    assert_eq!(cell.load(), 0x1000);
    drop(guard);
    gap.close();
}
