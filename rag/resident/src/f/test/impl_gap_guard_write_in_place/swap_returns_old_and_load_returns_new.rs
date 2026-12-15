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
use std::result::Result::Ok;
use crate::a::kernel_mode::KernelMode::Batch;
use crate::a::level::LevelLevel::Root;

#[test]
fn swap_returns_old_and_load_returns_new() {
    let mut db = doorbell_with_gap(3, 0);
    let gap = db.poll().unwrap().unwrap();
    let guard = GapGuard::enter(&gap, Batch);
    let cell = PtrCell::new_local(Root, 0x1000);
    assert_eq!(cell.level(), LevelLevel::Root);
    assert_eq!(guard.swap_ptr(& cell, 0x2000), Ok(0x1000));
    assert_eq!(cell.load(), 0x2000);
    assert_eq!(guard.swap_ptr(& cell, 0x3000), Ok(0x2000));
    assert_eq!(guard.gap_range(), (1, 3));
    drop(guard);
    gap.close();
}
