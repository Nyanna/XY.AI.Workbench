use crate::a::change_error::ChangeError;
use crate::i::change_handle::ChangeHandle;
use crate::b::change_status::ChangeStatus;
use crate::d::event::Event;
use crate::b::event_error::EventError;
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
use std::iter::Iterator;
use std::ops::Deref;
use std::sync::Arc;
use std::vec::Vec;

#[test]
fn fifo_and_event_signalled() {
    let sync = KernelSync::new(8);
    let l = laneKernel();
    let log = Arc::new(Mutex::new(Vec::new()));
    let hs: Vec<_> = (0..3)
        .map(|i| sync.submit(&l, ok_change(&log, i)).unwrap())
        .collect();
    assert_eq!(sync.gap_begin(&l, GapKind::BatchEnd, LONG), 3);
    sync.gap_end(&l);
    assert_eq!(*log.lock(), vec![0, 1, 2]);
    for h in &hs {
        assert_eq!(h.status(), ChangeStatus::Applied);
        assert!(h.event().is_complete().unwrap());
    }
    assert_eq!(sync.pending(&l), 0);
}
