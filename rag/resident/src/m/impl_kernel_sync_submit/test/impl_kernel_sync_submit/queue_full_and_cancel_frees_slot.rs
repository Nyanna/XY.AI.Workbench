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
use std::ops::Deref;
use std::option::Option::Some;
use std::sync::Arc;
use std::vec::Vec;

#[test]
fn queue_full_and_cancel_frees_slot() {
    let sync = KernelSync::new(1);
    let l = laneKernel();
    let log = Arc::new(Mutex::new(Vec::new()));
    let h = sync.submit(&l, ok_change(&log, 1)).unwrap();
    assert_eq!(
        sync.submit(&l, ok_change(&log, 2)).err(),
        Some(SyncErrorKernel::QueueFull)
    );
    assert!(h.cancel());
    assert!(!h.cancel());
    assert_eq!(h.status(), ChangeStatus::Cancelled);
    assert!(h.event().is_complete().unwrap());
    sync.submit(&l, ok_change(&log, 3)).unwrap();
    assert_eq!(sync.gap_begin(&l, GapKind::BatchEnd, LONG), 1);
    assert_eq!(*log.lock(), vec![3]);
}
