use crate::b::doorbell::Doorbell;
use crate::c::doorbell_error::DoorbellError;
use crate::c::gap::Gap;
use crate::d::gap_guard::GapGuard;
use crate::a::kernel_mode::KernelMode;
use crate::a::level::LevelLevel;
use crate::b::mutation_error::MutationError;
use crate::b::ptr_cell::PtrCell;
use crate::f::impl_gap_guard_write_in_place::tests::doorbell_with_gap::doorbell_with_gap;
use crate::a::kernel_mode::KernelMode::Batch;
use crate::a::level::LevelLevel::SegmentTable;

#[test]
fn guard_does_not_close_gap() {
    let mut db = doorbell_with_gap(2, 0);
    let gap = db.poll().unwrap().unwrap();
    {
        let guard = GapGuard::enter(&gap, Batch);
        let cell = PtrCell::new_local(SegmentTable, 8);
        guard.swap_ptr(&cell, 16).unwrap();
        assert_eq!(guard.mode(), KernelMode::Batch);
    }
    gap.close();
    assert_eq!(db.acked(), 2);
}
