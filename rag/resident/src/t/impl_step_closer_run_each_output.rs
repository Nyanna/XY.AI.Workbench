use crate::f::step_output::StepOutput;
use crate::t::op_error::op_error;
use crate::t::panic_reason::panic_reason;
use crate::t::resident_engine_types::ResidentStep;
use crate::t::resident_task_error::ResidentTaskError;
use crate::t::step_closer::StepCloser;
use std::iter::IntoIterator;
use std::ops::Fn;
use std::panic::AssertUnwindSafe;
use std::panic::catch_unwind;
use std::result::Result::Err;
use std::result::Result;
use std::vec::Vec;

impl StepCloser {
    /// Like `run_each`, for steps whose output may stay on the device.
    pub(crate) fn run_each_output<F>(&self, steps: Vec<ResidentStep>, op: F)
    where
        F: Fn(&ResidentStep) -> Result<StepOutput, ResidentTaskError>,
    {
        for mut step in steps {
            let kind = step.step.node.operation.kind();
            let outcome = catch_unwind(AssertUnwindSafe(|| op(&step))).unwrap_or_else(|payload| {
                Err(op_error(self.device, kind, panic_reason(payload.as_ref())))
            });
            self.close_output(&mut step, outcome);
        }
    }
}
