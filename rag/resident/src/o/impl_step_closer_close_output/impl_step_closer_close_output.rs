use crate::g::chain_input::ChainInput;
use crate::a::device_class::DeviceClass;
use crate::b::device_counters::DeviceCounters;
use crate::l::engine_step::EngineStep;
use crate::h::op_meta::OpMeta;
use crate::a::operation_kind::OperationKind;
use crate::g::operation_node::OperationNode;
use crate::h::planned_operation::PlannedOperation;
use crate::d::queue::Queue;
use crate::m::resident_step::ResidentStep;
use crate::c::resident_task::ResidentTask;
use crate::b::resident_task_error::ResidentTaskError;
use crate::n::step_closer::StepCloser;
use crate::o::impl_step_closer_close_output::b::step_error::StepError;
use crate::f::step_output::StepOutput;
use crate::i::step_payload::StepPayload;
use crate::a::step_report::StepReport;
use crate::a::task_id::TaskId;
use crate::f::withdraw_pending::withdraw_pending;
use crate::b::resident_task_error::ResidentTaskError::Contract;
use std::cmp::PartialEq;
use std::ops::Deref;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use crate::g::chain_input::ChainInput::FileWrite;
use crate::f::step_output::StepOutput::Ram;
use crate::d::ram_data::RamData::FileIndex;
use crate::c::file_index_status::FileIndexStatus;
use crate::c::file_index_status::FileIndexStatus::{NoText, Indexed};
use crate::d::index::Index;
use crate::g::index_store::IndexStore;
use crate::b::resident_task_error::ResidentTaskError::Index as IndexError;
impl StepCloser {
    /// Like `close`, for outputs that may stay on the device.
    pub(crate) fn close_output(
        &self,
        step: &mut ResidentStep,
        outcome: Result<StepOutput, ResidentTaskError>,
    ) {
        let kind = step.step.node.operation.kind();
        let error = match outcome {
            Ok(output) => {
                self.counters.add(self.device, kind, 1);
                match step.step.finish(output, &*step.sink) {
                    Ok(report) => {
                        if report.task_finished {
                            if let FileWrite(_, batch) = &step.step.node.input {
                                let result = file_write_status(
                                        &batch.store,
                                        batch.persist,
                                        batch.embedded,
                                    )
                                    .map(|status| Ram(FileIndex(status)));
                                let _ = step.step.node.task.complete(result);
                            }
                        }
                        return;
                    }
                    Err(e) => {
                        Contract(
                            format!("{kind:?} step could not continue its chain: {e:?}"),
                        )
                    }
                }
            }
            Err(error) => error,
        };
        let id = step.step.node.task_id;
        let own = &self.own;
        let shared = &self.shared;
        step.step
            .fail(
                error,
                || {
                    let matches = |meta: &OpMeta| meta.task_id == id;
                    withdraw_pending(own, matches)
                        + shared
                            .as_ref()
                            .map_or(0, |queue| withdraw_pending(queue, matches))
                },
            );
    }
}
pub(crate) fn file_write_status(
    store: &IndexStore,
    persist: bool,
    embedded: usize,
) -> Result<FileIndexStatus, ResidentTaskError> {
    if persist {
        store.save().map_err(|error| IndexError(error.to_string()))?;
    }
    if store.stamps().is_empty() { Ok(NoText) } else { Ok(Indexed { embedded }) }
}
