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
use std::clone::Clone;
use std::iter::Iterator;
use std::mem::drop;
use std::sync::Arc;
use std::sync::atomic::AtomicBool;
use std::sync::atomic::Ordering;
use std::thread;
use crate::a::kernel_mode::KernelMode::Persistent;
use std::sync::atomic::Ordering::Relaxed;
use std::thread::spawn;

#[test]
fn persistent_torn_read_yields_only_old_or_new_elements() {
    const N: usize = 64;
    let region = mock_region(N);
    region.write(0, &[1u8; N]).unwrap();
    let reader_region = region.clone();
    let stop = Arc::new(AtomicBool::new(false));
    let stop_r = Arc::clone(&stop);
    let reader = spawn(move || {
        let mut buf = [0u8; N];
        while !stop_r.load(Relaxed) {
            for i in 0..N {
                let mut b = [0u8; 1];
                reader_region.read(i, &mut b).unwrap();
                buf[i] = b[0];
            }
            assert!(buf.iter().all(|& v | v == 1 || v == 2));
        }
    });
    let mut db = doorbell_with_gap(1, 0);
    let gap = db.poll().unwrap().unwrap();
    let guard = GapGuard::enter(&gap, Persistent);
    for i in 0..2000 {
        let v = if i % 2 == 0 { 2u8 } else { 1u8 };
        guard.write_in_place(&region, 0, &[v; N]).unwrap();
    }
    stop.store(true, Relaxed);
    reader.join().unwrap();
    drop(guard);
    gap.close();
}
