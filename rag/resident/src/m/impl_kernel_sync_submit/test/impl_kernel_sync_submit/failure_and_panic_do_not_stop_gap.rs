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
use std::boxed::Box;
use std::convert::Into;
use std::result::Result::Err;
use std::sync::Arc;
use std::vec::Vec;

#[test]
fn failure_and_panic_do_not_stop_gap() {
    let sync = KernelSync::new(8);
    let l = laneKernel();
    let log = Arc::new(Mutex::new(Vec::new()));
    let h1 = sync
        .submit(&l, Box::new(|_| Err(ChangeError::Failed("x".into()))))
        .unwrap();
    let h2 = sync.submit(&l, Box::new(|_| panic!("boom"))).unwrap();
    let h3 = sync.submit(&l, ok_change(&log, 3)).unwrap();
    assert_eq!(sync.gap_begin(&l, GapKind::BatchEnd, LONG), 3);
    assert_eq!(h1.status(), ChangeStatus::Failed(ChangeError::Failed("x".into())));
    assert_eq!(h2.status(), ChangeStatus::Failed(ChangeError::Failed("boom".into())));
    assert_eq!(h3.status(), ChangeStatus::Applied);
}
