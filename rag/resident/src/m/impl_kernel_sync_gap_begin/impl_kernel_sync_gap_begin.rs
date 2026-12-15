use crate::a::change_error::ChangeError;
use crate::b::change_status::ChangeStatus;
use crate::a::device_handle::DeviceHandle;
use crate::h::entry_kernel::EntryKernel;
use crate::f::gap_context::GapContext;
use crate::a::gap_kind::GapKind;
use crate::k::kernel_sync::KernelSync;
use crate::e::lane::Lane;
use crate::i::lane_state::LaneState;
use crate::f::lane_key::lane_key;
use std::cmp::PartialOrd;
use std::ops::FnOnce;
use std::option::Option::None;
use std::option::Option::Some;
use std::panic::AssertUnwindSafe;
use std::panic::catch_unwind;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::string::String;
use std::string::ToString;
use std::sync::atomic::Ordering;
use std::time::Duration;
use std::time::Instant;
use crate::b::change_status::ChangeStatus::Applied;
use std::sync::atomic::Ordering::AcqRel;

impl KernelSync {
    pub(crate) fn gap_begin(&self, lane: &Lane, kind: GapKind, budget: Duration) -> usize {
        let Some(state) = self.lane_state(lane_key(lane)) else {
            return 0;
        };
        if state.open.swap(true, AcqRel) {
            return 0;
        }
        let start = Instant::now();
        let device = lane.device();
        let ctx = GapContext {
            lane,
            device: &device,
            kind,
            start,
            budget,
        };
        let mut done = 0usize;
        while start.elapsed() < budget {
            let Some(entry) = state.queue.pop() else {
                break;
            };
            if !entry.try_start() {
                continue;
            }
            let change = entry.change.lock().take();
            let status = match change {
                Some(change) => {
                    match catch_unwind(AssertUnwindSafe(|| change(&ctx))) {
                        Ok(Ok(())) => Applied,
                        Ok(Err(e)) => ChangeStatus::Failed(e),
                        Err(payload) => {
                            let msg = payload
                                .downcast_ref::<&str>()
                                .map(|s| s.to_string())
                                .or_else(|| payload.downcast_ref::<String>().cloned())
                                .unwrap_or_else(|| "panic in change".to_string());
                            ChangeStatus::Failed(ChangeError::Failed(msg))
                        }
                    }
                }
                None => {
                    ChangeStatus::Failed(
                        ChangeError::Failed("change missing".to_string()),
                    )
                }
            };
            entry.finish(status);
            done += 1;
        }
        done
    }
}
