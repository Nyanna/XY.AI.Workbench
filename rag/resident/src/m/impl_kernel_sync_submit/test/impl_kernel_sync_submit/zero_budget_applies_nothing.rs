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
use std::sync::Arc;
use std::time::Duration;
use std::vec::Vec;

#[test]
fn zero_budget_applies_nothing() {
    let sync = KernelSync::new(4);
    let l = laneKernel();
    let log = Arc::new(Mutex::new(Vec::new()));
    let h = sync.submit(&l, ok_change(&log, 1)).unwrap();
    assert_eq!(sync.gap_begin(&l, GapKind::BatchEnd, Duration::ZERO), 0);
    sync.gap_end(&l);
    assert_eq!(h.status(), ChangeStatus::Pending);
    assert_eq!(sync.gap_begin(&l, GapKind::BatchEnd, LONG), 1);
}
