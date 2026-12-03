use crate::f::step_output::StepOutput;
use crate::f::withdraw_pending::withdraw_pending;
use crate::h::op_meta::OpMeta;
use crate::t::resident_engine_types::ResidentStep;
use crate::t::resident_task_error::ResidentTaskError;
use crate::t::step_closer::StepCloser;
use std::option::Option::Some;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;

impl StepCloser {
    /// Like `close`, for outputs that may stay on the device.
    pub(crate) fn close_output(
        &self,
        step: &mut ResidentStep,
        outcome: Result<StepOutput, ResidentTaskError>,
    ) {
        let kind = step.step.node.operation.kind();
        let error = match outcome {
            Ok(output) => match step.step.finish(output, &*step.sink) {
                Ok(_) => {
                    self.counters.add(self.device, kind, 1);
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
