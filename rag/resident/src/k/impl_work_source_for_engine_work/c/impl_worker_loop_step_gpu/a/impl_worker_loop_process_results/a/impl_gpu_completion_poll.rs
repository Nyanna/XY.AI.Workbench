use crate::a::done::DONE;
use crate::f::entry_gpu::EntryGpu;
use crate::d::event::Event;
use crate::b::event_error::EventError;
use crate::f::finished_lane::FinishedLane;
use crate::g::gpu_completion::GpuCompletion;
use crate::e::lane::Lane;
use crate::a::pending_gpu::PENDINGGpu;
use crate::a::slot_gpu::SlotGpu;
use crate::a::taken_via::TakenVia;
use crate::a::lock::lock;
use log::debug;
use log::warn;
use std::cmp::PartialEq;
use std::ops::Index;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::sync::atomic::Ordering;
use std::vec::Vec;
use crate::a::taken_via::TakenVia::Callback;
use crate::a::taken_via::TakenVia::EventQuery;
use std::sync::atomic::Ordering::AcqRel;
use std::sync::atomic::Ordering::Acquire;

impl GpuCompletion {
    /// Takes all lanes that are finished by callback entry or by event query.
    /// Non-blocking.
    pub(crate) fn poll(&self) -> Vec<FinishedLane> {
        let mut finished = Vec::new();
        let mut entries = lock(&self.entries);
        let mut i = 0;
        while i < entries.len() {
            let entry = &entries[i];
            let queried = match entry.slot.state.load(Acquire) {
                DONE => Ok(()),
                PENDINGGpu => {
                    match entry.event.is_complete() {
                        Ok(true) => Ok(()),
                        Ok(false) => {
                            i += 1;
                            continue;
                        }
                        Err(e) => Err(e),
                    }
                }
                _ => {
                    i += 1;
                    continue;
                }
            };
            let previous = entry.slot.state.swap(TAKEN, AcqRel);
            if previous == TAKEN {
                i += 1;
                continue;
            }
            let entry = entries.remove(i);
            let (via, result) = if previous == DONE {
                (Callback, Ok(()))
            } else {
                (EventQuery, queried)
            };
            match &result {
                Err(e) => {
                    warn!(
                        "gpu completion: event query failed (tag {}): {}", entry.tag, e
                    )
                }
                Ok(()) if via == EventQuery => {
                    debug!("gpu completion: tag {} found by event query", entry.tag)
                }
                Ok(()) => {}
            }
            finished
                .push(FinishedLane {
                    lane: entry.lane,
                    event: entry.event,
                    tag: entry.tag,
                    result,
                    via,
                });
        }
        finished
    }
}

pub(crate) const TAKEN: u8 = 2;
