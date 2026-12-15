use crate::b::doorbell::Doorbell;
use crate::a::doorbell_cell::DoorbellCell;
use crate::c::doorbell_error::DoorbellError;
use crate::c::gap::Gap;
use crate::d::gap_guard::GapGuard;
use crate::a::kernel_mode::KernelMode;
use crate::a::level::LevelLevel;
use crate::b::mutation_error::MutationError;
use crate::b::ptr_cell::PtrCell;
use std::mem::drop;
use std::sync::atomic::Ordering;
use crate::a::kernel_mode::KernelMode::Batch;
use crate::a::level::LevelLevel::OffsetTable;
use std::sync::atomic::Ordering::Release;

#[test]
fn guard_leaves_acked_unchanged_before_close() {
    let acked = DoorbellCell::new_local();
    let completed = DoorbellCell::new_local();
    completed.test_store(5, Release);
    let probe = acked.share();
    let mut db = Doorbell::new(completed, acked);
    let gap = db.poll().unwrap().unwrap();
    let guard = GapGuard::enter(&gap, Batch);
    let cell = PtrCell::new_local(OffsetTable, 8);
    guard.swap_ptr(&cell, 16).unwrap();
    assert_eq!(probe.test_load(Ordering::Acquire), 0);
    drop(guard);
    gap.close();
    assert_eq!(probe.test_load(Ordering::Acquire), 5);
}
