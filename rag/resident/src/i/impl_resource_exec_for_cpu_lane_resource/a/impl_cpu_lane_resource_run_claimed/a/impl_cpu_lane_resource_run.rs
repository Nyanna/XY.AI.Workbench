use crate::b::batch_meta::BatchMeta;
use crate::b::batch_payload::BatchPayload;
use crate::f::batch_runner::BatchRunner;
use crate::c::claim_queue::ClaimQueue;
use crate::h::cpu_lane_resource::CpuLaneResource;
use crate::a::device_handle::DeviceHandle;
use crate::b::event_error::EventError;
use crate::b::exec_batch::ExecBatch;
use crate::e::formed::Formed;
use crate::f::has_resource_requirements::HasResourceRequirements;
use crate::e::lane::Lane;
use crate::a::launch::Launch;
use log::error;
use std::marker::Send;
use std::marker::Sync;
use std::mem::drop;
use std::panic::AssertUnwindSafe;
use std::panic::catch_unwind;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::string::ToString;
use crate::a::device_handle::DeviceHandle::CpuHandle;
use crate::a::launch::Launch::Finished;
use crate::a::launch::Launch::Pending;

impl<M, P> CpuLaneResource<M, P>
where
    P: BatchPayload,
    M: BatchMeta + HasResourceRequirements + Send + Sync + 'static, {
    /// Runs the batch on `lane` and completes its claims; a panicking runner abandons them.
    pub(crate) fn run(&self, lane: &mut Lane, formed: Formed<M, P>) {
        let Formed { mut batch, claims, .. } = formed;
        let outcome = catch_unwind(AssertUnwindSafe(|| self.runner.run(lane, &mut batch)));
        let completed = match outcome {
            Ok(Finished) => {
                drop(batch);
                true
            }
            Ok(Pending) => {
                error!("cpu lane batching: runner left a batch pending");
                let result = Err(EventError {
                    device: CpuHandle,
                    cause: "cpu batches run synchronously".to_string(),
                });
                let collected = catch_unwind(
                    AssertUnwindSafe(|| self.runner.collect(lane, batch, result)),
                );
                if collected.is_err() {
                    error!("cpu lane batching: runner panicked in collect");
                }
                collected.is_ok()
            }
            Err(_) => {
                error!("cpu lane batching: runner panicked in run");
                drop(batch);
                false
            }
        };
        if completed {
            for claim in claims {
                claim.complete(Ok(()));
            }
        } else {
            drop(claims);
        }
    }
}
