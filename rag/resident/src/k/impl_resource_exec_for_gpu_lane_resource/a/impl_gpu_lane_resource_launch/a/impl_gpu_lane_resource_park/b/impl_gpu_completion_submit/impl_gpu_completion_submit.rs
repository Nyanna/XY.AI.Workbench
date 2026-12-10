use crate::k::impl_resource_exec_for_gpu_lane_resource::a::impl_gpu_lane_resource_launch::a::impl_gpu_lane_resource_park::a::completion_callback::CompletionCallback;
use crate::f::entry_gpu::EntryGpu;
use crate::d::event::Event;
use crate::g::gpu_completion::GpuCompletion;
use crate::e::lane::Lane;
use crate::a::pending_gpu::PENDINGGpu;
use crate::a::slot_gpu::SlotGpu;
use crate::b::stream_backend::StreamBackend;
use crate::b::subengine_notifier::SubengineNotifier;
use crate::a::lock::lock;
use log::warn;
use std::boxed::Box;
use std::clone::Clone;
use std::mem::drop;
use std::option::Option::Some;
use std::result::Result::Err;
use std::sync::Arc;
use std::sync::atomic::AtomicU8;

impl GpuCompletion {
    /// Puts an in-flight lane under tracking. `event` is the event recorded on
    /// `lane` after the submitted work.
    pub(crate) fn submit(&self, lane: Lane, event: Event, tag: u64) -> CompletionCallback {
        let slot = Arc::new(SlotGpu {
            state: AtomicU8::new(PENDINGGpu),
        });
        let mut entries = lock(&self.entries);
        entries
            .push(EntryGpu {
                slot: Arc::clone(&slot),
                lane,
                event,
                tag,
            });
        let registered = CompletionCallback {
            slot: Arc::clone(&slot),
            notifier: self.notifier.clone(),
        };
        if let Some(stream) = entries.last().and_then(|e| e.lane.stream()) {
            if let Err(cause) = stream
                .notify_on_complete(Box::new(move || registered.fire()))
            {
                log::warn!(
                    "gpu completion: stream notification failed (tag {tag}): {cause}"
                );
            }
        }
        drop(entries);
        CompletionCallback {
            slot,
            notifier: self.notifier.clone(),
        }
    }
}
