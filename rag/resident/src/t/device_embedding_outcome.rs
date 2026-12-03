use crate::a::operation_kind::OperationKind;
use crate::a::row_span::RowSpan;
use crate::b::region_handle::RegionHandle;
use crate::f::step_output::StepOutput;
use crate::t::device_class::DeviceClass;
use crate::t::embedding_contract::embedding_contract;
use crate::t::gpu_workspace::GpuWorkspace;
use crate::t::op_error::op_error;
use crate::t::resident_engine_types::ResidentStep;
use crate::t::resident_task_error::ResidentTaskError;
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
            .map_err(|e| op_error(device, OperationKind::Embedding, e))
    });
    if outcome.is_err() {
        workspace.release(handle);
    }
    outcome.map(StepOutput::Device)
}
