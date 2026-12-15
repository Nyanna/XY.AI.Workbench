use crate::b::doorbell::Doorbell;
use crate::c::doorbell_error::DoorbellError;
use crate::c::gap::Gap;
use crate::d::gap_guard::GapGuard;
use crate::a::kernel_mode::KernelMode;
use crate::a::level::LevelLevel;
use crate::b::mutation_error::MutationError;
use crate::b::ptr_cell::PtrCell;
use crate::f::impl_gap_guard_write_in_place::tests::doorbell_with_gap::doorbell_with_gap;
use std::clone::Clone;
use std::mem::drop;
use std::result::Result::Ok;
use std::sync::Arc;
use std::sync::atomic::AtomicBool;
use std::sync::atomic::Ordering;
use std::thread;
use crate::a::kernel_mode::KernelMode::Persistent;
use crate::a::level::LevelLevel::LookupTable;
use std::sync::atomic::Ordering::Relaxed;
use std::thread::spawn;

#[test]
fn reader_sees_only_old_or_new() {
    const OLD: u64 = 0x1000;
    const NEW: u64 = 0x2000;
    let cell = PtrCell::new_local(LookupTable, OLD);
    let reader_cell = cell.share();
    let stop = Arc::new(AtomicBool::new(false));
    let stop_r = Arc::clone(&stop);
    let reader = spawn(move || {
        let mut n = 0u64;
        while !stop_r.load(Relaxed) {
            let v = reader_cell.load();
            assert!(v == OLD || v == NEW, "unexpected value {v:#x}");
            n += 1;
        }
        n
    });
    let mut db = doorbell_with_gap(1, 0);
    let gap = db.poll().unwrap().unwrap();
    let guard = GapGuard::enter(&gap, Persistent);
    for i in 0..100_000 {
        let (next, prev) = if i % 2 == 0 { (NEW, OLD) } else { (OLD, NEW) };
        assert_eq!(guard.swap_ptr(& cell, next), Ok(prev));
    }
    stop.store(true, Relaxed);
    assert!(reader.join().unwrap() > 0);
    drop(guard);
    gap.close();
}
