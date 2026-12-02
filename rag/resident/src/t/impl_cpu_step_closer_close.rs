use crate::d::ram_data::RamData;
use crate::f::step_output::StepOutput;
use crate::f::withdraw_pending::withdraw_pending;
use crate::h::op_meta::OpMeta;
use crate::t::cpu_step_closer::CpuStepCloser;
use crate::t::device_class::DeviceClass;
use crate::t::resident_engine_types::ResidentStep;
use crate::t::resident_task_error::ResidentTaskError;
use std::option::Option::Some;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;

impl CpuStepCloser {
    /// Finishes the step with `outcome` and counts it, or fails its task. A step whose chain
    /// cannot continue fails with a contract error.
    pub(crate) fn close(
        &self,
        step: &mut ResidentStep,
        outcome: Result<RamData, ResidentTaskError>,
    ) {
        let kind = step.step.node.operation.kind();
        let error = match outcome {
            Ok(data) => match step.step.finish(StepOutput::Ram(data), &*step.sink) {
                Ok(_) => {
                    self.counters.add(DeviceClass::Cpu, kind, 1);
                    return;
                }
                Err(e) => ResidentTaskError::Contract(format!(
                    "{kind:?} step could not continue its chain: {e:?}"
                )),
            },
            Err(error) => error,
        };
        let id = step.step.node.task_id;
        let own = &self.own;
        let shared = &self.shared;
        step.step.fail(error, || {
            let matches = |meta: &OpMeta| meta.task_id == id;
            withdraw_pending(own, matches)
                + shared.as_ref().map_or(0, |queue| withdraw_pending(queue, matches))
        });
    }
}
