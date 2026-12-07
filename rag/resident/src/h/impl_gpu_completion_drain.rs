use crate::a::lock::lock;
use crate::a::taken_via::TakenVia;
use crate::f::finished_lane::FinishedLane;
use crate::g::gpu_completion::GpuCompletion;
use std::sync::atomic::Ordering;

impl GpuCompletion {
    pub(crate) fn drain(&self) -> Vec<FinishedLane> {
        let entries = std::mem::take(&mut *lock(&self.entries));
        entries.into_iter().map(|entry| {
            let result = entry.event.wait();
            entry.slot.state.store(2, Ordering::Release);
            FinishedLane {
                lane: entry.lane,
                event: entry.event,
                tag: entry.tag,
                result,
                via: TakenVia::EventQuery,
            }
        }).collect()
    }
}
