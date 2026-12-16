use crate::a::device_class::DeviceClass;
use crate::e::device_result::DeviceResult;
use crate::l::engine_step::EngineStep;
use crate::h::gpu_workspace::GpuWorkspace;
use crate::b::region_handle::RegionHandle;
use crate::m::resident_step::ResidentStep;
use crate::c::resident_task::ResidentTask;
use crate::b::resident_task_error::ResidentTaskError;
use crate::a::row_span::RowSpan;
use crate::f::step_output::StepOutput;
use crate::n::embedding_contract::embedding_contract;
use crate::c::op_error::op_error;
use crate::a::operation_kind::OperationKind::Embedding;
use crate::f::step_output::StepOutput::Device as StepOutputDevice;
use std::result::Result;

/// Device output of one Embedding step whose rows were staged in `handle`; the region is
/// released if the step cannot take it.
pub(crate) fn device_embedding_outcome(
    step: &ResidentStep,
    span: RowSpan,
    handle: RegionHandle,
    dim: usize,
    device: DeviceClass,
    workspace: &GpuWorkspace,
) -> Result<StepOutput, ResidentTaskError> {
    let outcome = embedding_contract(step, dim, device).and_then(|()| {
        workspace
            .device_result(handle, span.rows, dim)
            .map_err(|e| op_error(device, Embedding, e))
    });
    if outcome.is_err() {
        workspace.release(handle);
    }
    outcome.map(StepOutputDevice)
}
