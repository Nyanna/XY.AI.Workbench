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
use std::result::Result::Ok;
use std::sync::Arc;
use std::sync::atomic::AtomicUsize;
use std::sync::atomic::Ordering;
use std::vec::Vec;

#[test]
fn nested_gap_begin_is_noop_and_gap_end_reopens() {
    let sync = Arc::new(KernelSync::new(8));
    let l = laneKernel();
    let log = Arc::new(Mutex::new(Vec::new()));
    sync.gap_end(&l);
    let inner = Arc::new(AtomicUsize::new(99));
    let (s2, i2) = (sync.clone(), inner.clone());
    let lp = &l as *const Lane as usize;
    sync.submit(
        &l,
        Box::new(move |ctx| {
            assert_eq!(lp, ctx.lane as *const Lane as usize);
            i2.store(s2.gap_begin(ctx.lane, ctx.kind, LONG), Ordering::SeqCst);
            Ok(())
        }),
    )
    .unwrap();
    assert_eq!(sync.gap_begin(&l, GapKind::CommSlot, LONG), 1);
    assert_eq!(inner.load(Ordering::SeqCst), 0);
    sync.gap_end(&l);
    sync.submit(&l, ok_change(&log, 1)).unwrap();
    assert_eq!(sync.gap_begin(&l, GapKind::BatchEnd, LONG), 1);
}
