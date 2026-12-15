use crate::f::entry_gpu::EntryGpu;
use crate::d::event::Event;
use crate::b::event_error::EventError;
use crate::f::finished_lane::FinishedLane;
use crate::g::gpu_completion::GpuCompletion;
use crate::e::lane::Lane;
use crate::a::slot_gpu::SlotGpu;
use crate::a::taken_via::TakenVia;
use crate::a::lock::lock;
use std::iter::IntoIterator;
use std::iter::Iterator;
use std::ops::DerefMut;
use std::sync::atomic::Ordering;
use std::vec::Vec;
use crate::a::taken_via::TakenVia::EventQuery;
use std::mem::take;
use std::sync::atomic::Ordering::Release;

impl GpuCompletion {
    pub(crate) fn drain(&self) -> Vec<FinishedLane> {
        let entries = take(&mut *lock(&self.entries));
        entries.into_iter().map(|entry| {
            let result = entry.event.wait();
            entry.slot.state.store(2, Release);
            FinishedLane {
                lane: entry.lane,
                event: entry.event,
                tag: entry.tag,
                result,
                via: EventQuery,
            }
        }).collect()
    }
}
