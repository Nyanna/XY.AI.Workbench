use crate::b::batch_payload::BatchPayload;
use crate::k::cpu_context::CpuContext;
use crate::b::exec_batch::ExecBatch;
use std::marker::Sized;

/// Payload executable on the CPU. Must complete or fail every task of the batch before returning.
pub(crate) trait CpuPayload: BatchPayload + Sized {
    fn execute_batch(batch: ExecBatch<Self>, ctx: &CpuContext<'_>);
}
