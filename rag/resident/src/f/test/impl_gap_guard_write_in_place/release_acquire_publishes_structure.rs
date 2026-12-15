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
use std::iter::Iterator;
use std::mem::drop;
use std::sync::Arc;
use std::sync::atomic::AtomicU64;
use std::sync::atomic::Ordering;
use std::thread;
use std::vec::Vec;
use crate::a::kernel_mode::KernelMode::Batch;
use crate::a::level::LevelLevel::Segment;
use std::hint::spin_loop;
use std::sync::atomic::Ordering::Relaxed;
use std::thread::spawn;

#[test]
fn release_acquire_publishes_structure() {
    let data: Arc<Vec<AtomicU64>> = Arc::new(
        (0..16).map(|_| AtomicU64::new(0)).collect(),
    );
    let cell = PtrCell::new_local(Segment, 8);
    let reader_cell = cell.share();
    let reader_data = Arc::clone(&data);
    let reader = spawn(move || {
        loop {
            if reader_cell.load() == 0x4000 {
                for slot in reader_data.iter() {
                    assert_eq!(slot.load(Ordering::Relaxed), 0xABCD);
                }
                break;
            }
            spin_loop();
        }
    });
    for slot in data.iter() {
        slot.store(0xABCD, Relaxed);
    }
    let mut db = doorbell_with_gap(1, 0);
    let gap = db.poll().unwrap().unwrap();
    let guard = GapGuard::enter(&gap, Batch);
    guard.swap_ptr(&cell, 0x4000).unwrap();
    reader.join().unwrap();
    drop(guard);
    gap.close();
}
