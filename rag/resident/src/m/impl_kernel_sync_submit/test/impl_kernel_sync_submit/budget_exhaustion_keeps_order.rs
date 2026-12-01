use crate::a::change_error::ChangeError;
use crate::i::change_handle::ChangeHandle;
use crate::f::gap_context::GapContext;
use crate::a::gap_kind::GapKind;
use crate::k::kernel_sync::KernelSync;
#[cfg(test)]
use crate::m::impl_kernel_sync_submit::impl_kernel_sync_submit::tests::long::LONG;
use crate::e::lane::Lane;
use crate::m::impl_kernel_sync_submit::a::sync_error_kernel::SyncErrorKernel;
#[cfg(test)]
use crate::m::impl_kernel_sync_submit::impl_kernel_sync_submit::tests::lane_kernel::laneKernel;
#[cfg(test)]
use crate::m::impl_kernel_sync_submit::impl_kernel_sync_submit::tests::ok_change::ok_change;
use parking_lot::Mutex;
use std::boxed::Box;
use std::clone::Clone;
use std::ops::Deref;
use std::result::Result::Ok;
use std::sync::Arc;
use std::time::Duration;
use std::vec::Vec;

#[test]
fn budget_exhaustion_keeps_order() {
    let sync = KernelSync::new(8);
    let l = laneKernel();
    let log = Arc::new(Mutex::new(Vec::new()));
    let slow_log = log.clone();
    sync.submit(
        &l,
        Box::new(move |_| {
            std::thread::sleep(Duration::from_millis(30));
            slow_log.lock().push(0);
            Ok(())
        }),
    )
    .unwrap();
    sync.submit(&l, ok_change(&log, 1)).unwrap();
    sync.submit(&l, ok_change(&log, 2)).unwrap();
    assert_eq!(
        sync.gap_begin(&l, GapKind::BatchEnd, Duration::from_millis(10)),
        1
    );
    sync.gap_end(&l);
    assert_eq!(sync.pending(&l), 2);
    assert_eq!(sync.gap_begin(&l, GapKind::BatchEnd, LONG), 2);
    assert_eq!(*log.lock(), vec![0, 1, 2]);
}
