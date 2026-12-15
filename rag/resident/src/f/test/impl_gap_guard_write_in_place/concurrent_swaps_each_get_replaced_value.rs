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
use std::thread;
use std::vec::Vec;
use crate::a::kernel_mode::KernelMode::Batch;
use crate::a::level::LevelLevel::Root;
use std::thread::spawn;

#[test]
fn concurrent_swaps_each_get_replaced_value() {
    let cell = PtrCell::new_local(Root, 8);
    let mut handles = Vec::new();
    for t in 1..=4u64 {
        let c = cell.share();
        handles
            .push(
                spawn(move || {
                    let mut db = doorbell_with_gap(1, 0);
                    let gap = db.poll().unwrap().unwrap();
                    let guard = GapGuard::enter(&gap, Batch);
                    let mut olds = Vec::new();
                    for i in 0..1000u64 {
                        let new = (t * 100_000 + i + 1) * 8;
                        olds.push((guard.swap_ptr(&c, new).unwrap(), new));
                    }
                    drop(guard);
                    gap.close();
                    olds
                }),
            );
    }
    let mut replaced = Vec::new();
    let mut installed = vec![8u64];
    for h in handles {
        for (old, new) in h.join().unwrap() {
            replaced.push(old);
            installed.push(new);
        }
    }
    let last = cell.load();
    installed.sort_unstable();
    replaced.push(last);
    replaced.sort_unstable();
    assert_eq!(installed, replaced);
}
