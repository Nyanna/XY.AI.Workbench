use crate::d::ram_data::RamData;
use crate::t::cpu_op_error::cpu_op_error;
use crate::t::cpu_step_closer::CpuStepCloser;
use crate::t::panic_reason::panic_reason;
use crate::t::resident_engine_types::ResidentStep;
use crate::t::resident_task_error::ResidentTaskError;
use std::iter::IntoIterator;
use std::ops::Fn;
use std::panic::AssertUnwindSafe;
use std::panic::catch_unwind;
use std::result::Result::Err;
use std::result::Result;
use std::vec::Vec;

impl CpuStepCloser {
    /// Runs `op` for each step on its own and closes the step; a panic fails only that step.
    pub(crate) fn run_each<F>(&self, steps: Vec<ResidentStep>, op: F)
    where
        F: Fn(&ResidentStep) -> Result<RamData, ResidentTaskError>,
    {
        for mut step in steps {
            let kind = step.step.node.operation.kind();
            let outcome = catch_unwind(AssertUnwindSafe(|| op(&step)))
                .unwrap_or_else(|payload| Err(cpu_op_error(kind, panic_reason(payload.as_ref()))));
            self.close(&mut step, outcome);
        }
    }
}

#[cfg(test)]
#[path = "test/impl_cpu_step_closer_run_each.rs"]
mod tests;
