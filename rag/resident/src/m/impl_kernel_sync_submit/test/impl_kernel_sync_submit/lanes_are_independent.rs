use crate::a::change_error::ChangeError;
use crate::i::change_handle::ChangeHandle;
use crate::b::change_status::ChangeStatus;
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
use std::sync::Arc;
use std::vec::Vec;

#[test]
fn lanes_are_independent() {
    let sync = KernelSync::new(8);
    let a = laneKernel();
    let b = laneKernel();
    let log = Arc::new(Mutex::new(Vec::new()));
    sync.submit(&a, ok_change(&log, 1)).unwrap();
    let hb = sync.submit(&b, ok_change(&log, 2)).unwrap();
    assert_eq!(sync.gap_begin(&a, GapKind::CommSlot, LONG), 1);
    assert_eq!(hb.status(), ChangeStatus::Pending);
    assert_eq!(*log.lock(), vec![1]);
}
