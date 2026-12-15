use crate::k::impl_resource_exec_for_gpu_lane_resource::a::impl_gpu_lane_resource_launch::a::impl_gpu_lane_resource_park::a::completion_callback::CompletionCallback;
use crate::a::done::DONE;
use crate::a::pending_gpu::PENDINGGpu;
use crate::a::slot_gpu::SlotGpu;
use crate::b::subengine_notifier::SubengineNotifier;
use std::panic::AssertUnwindSafe;
use std::panic::catch_unwind;
use std::sync::atomic::Ordering;
use std::sync::atomic::Ordering::AcqRel;
use std::sync::atomic::Ordering::Acquire;

impl CompletionCallback {
    /// Records the completion entry and raises `notify_result()`.
    /// Calls no GPU API, takes no lock and does not allocate.
    pub(crate) fn fire(self) {
        let _ = self
            .slot
            .state
            .compare_exchange(PENDINGGpu, DONE, AcqRel, Acquire);
        let _ = catch_unwind(AssertUnwindSafe(|| self.notifier.notify_result()));
    }
}
