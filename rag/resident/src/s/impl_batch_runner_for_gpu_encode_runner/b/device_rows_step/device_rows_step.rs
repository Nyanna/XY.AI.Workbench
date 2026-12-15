use crate::g::chain_input::ChainInput;
use crate::e::device_result::DeviceResult;
use crate::l::engine_step::EngineStep;
use crate::h::gpu_workspace::GpuWorkspace;
use crate::h::op_meta::OpMeta;
use crate::g::operation_descriptor::OperationDescriptor;
use crate::a::operation_kind::OperationKind;
use crate::g::operation_node::OperationNode;
use crate::f::operation_params::OperationParams;
use crate::h::planned_operation::PlannedOperation;
use crate::d::ram_data::RamData;
use crate::b::region_handle::RegionHandle;
use crate::m::resident_step::ResidentStep;
use crate::c::resident_task::ResidentTask;
use crate::b::resident_task_error::ResidentTaskError;
use crate::f::step_output::StepOutput;
use crate::i::step_payload::StepPayload;
use crate::c::cpu_op_error::cpu_op_error;
use crate::a::l2_normalize_rows::l2_normalize_rows;
use crate::n::rows_step::rows_step;
use crate::h::step_input::step_input;
use std::clone::Clone;
use std::cmp::PartialEq;
use std::option::Option::Some;
use std::option::Option;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::string::ToString;
use crate::a::operation_kind::OperationKind::DeviceToRam;
use crate::a::operation_kind::OperationKind::L2Normalization;
use crate::b::resident_task_error::ResidentTaskError::Contract;
use crate::d::ram_data::RamData::Floats;
use crate::f::step_output::StepOutput::Device;
use crate::f::step_output::StepOutput::Ram;
use std::option::Option::None;

/// Pooling, L2Normalization and DeviceToRam on the encoder resource of a GPU. Device input is
/// passed on unchanged while the step keeps its output on the device (the encoder already pooled
/// and normalized the rows); otherwise it is read into host memory and its region released.
/// `dimension` applies to steps whose parameters carry none.
pub(crate) fn device_rows_step(
    step: &ResidentStep,
    dimension: usize,
    workspace: Option<&GpuWorkspace>,
) -> Result<StepOutput, ResidentTaskError> {
    let op = &step.step.node.operation;
    let kind = op.kind();
    let dim = op.descriptor.params.dimension.unwrap_or(dimension);
    match step_input(&step.step.node.input) {
        Some(Device(result)) => {
            if !matches!(
                kind,
                OperationKind::Pooling | OperationKind::L2Normalization | OperationKind::DeviceToRam
            ) {
                return Err(cpu_op_error(kind, "the encoder resource does not run this operation"));
            }
            let workspace = workspace.ok_or_else(|| {
                Contract(format!("{kind:?}: device input without a workspace"))
            })?;
            workspace.rows_of(result, dim).map_err(Contract)?;
            if kind != DeviceToRam && !step.step.node.materialize() {
                return Ok(Device(result.clone()));
            }
            let mut rows = workspace.read_rows(result, dim).map_err(|e| {
                Contract(format!("{kind:?}: {e}"))
            })?;
            workspace.release(result.handle);
            if kind == L2Normalization {
                l2_normalize_rows(&mut rows, dim);
            }
            Ok(Ram(Floats(rows)))
        }
        Some(Ram(Floats(values))) if kind == DeviceToRam => {
            Ok(Ram(Floats(values.clone())))
        }
        None if kind == DeviceToRam => {
            Err(Contract("DeviceToRam expects rows".to_string()))
        }
        _ => rows_step(step, dimension).map(Ram),
    }
}
