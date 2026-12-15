use crate::a::change_error::ChangeError;
use crate::i::change_handle::ChangeHandle;
use crate::a::device_handle::DeviceHandle;
use crate::f::gap_context::GapContext;
use crate::a::gap_kind::GapKind;
use crate::k::kernel_sync::KernelSync;
use crate::e::lane::Lane;
use crate::m::impl_kernel_sync_submit::a::sync_error_kernel::SyncErrorKernel;
use crate::m::impl_kernel_sync_submit::impl_kernel_sync_submit::tests::lane_kernel::laneKernel;
use parking_lot::Mutex;
use std::boxed::Box;
use std::clone::Clone;
use std::cmp::PartialOrd;
use std::ops::DerefMut;
use std::option::Option::None;
use std::option::Option::Some;
use std::result::Result::Ok;
use std::sync::Arc;
use std::time::Duration;
use crate::a::gap_kind::GapKind::CommSlot;

#[test]
fn remaining_is_bounded_by_budget() {
    let sync = KernelSync::new(4);
    let l = laneKernel();
    let seen = Arc::new(Mutex::new(None));
    let s = seen.clone();
    sync.submit(
        &l,
        Box::new(move |ctx| {
            *s.lock() = Some((ctx.remaining(), ctx.kind, *ctx.device));
            Ok(())
        }),
    )
    .unwrap();
    sync.gap_begin(&l, CommSlot, Duration::from_secs(1));
    let (rem, kind, dev) = seen.lock().take().unwrap();
    assert!(rem <= Duration::from_secs(1));
    assert_eq!(kind, GapKind::CommSlot);
    assert_eq!(dev, DeviceHandle::CpuHandle);
}
