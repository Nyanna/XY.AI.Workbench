use crate::g::chain_input::ChainInput;
use crate::a::device_class::DeviceClass;
use crate::l::engine_step::EngineStep;
use crate::h::op_meta::OpMeta;
use crate::a::operation_kind::OperationKind;
use crate::g::operation_node::OperationNode;
use crate::h::planned_operation::PlannedOperation;
use crate::d::ram_data::RamData;
use crate::m::resident_step::ResidentStep;
use crate::c::resident_task::ResidentTask;
use crate::b::resident_task_error::ResidentTaskError;
use crate::n::step_closer::StepCloser;
use crate::f::step_output::StepOutput;
use crate::i::step_payload::StepPayload;
use crate::c::op_error::op_error;
use crate::a::panic_reason::panic_reason;
use std::convert::AsRef;
use std::ops::Fn;
use std::panic::AssertUnwindSafe;
use std::panic::catch_unwind;
use std::result::Result::Err;
use std::result::Result;
use std::vec::Vec;

impl StepCloser {
    /// Runs `op` for each step on its own and closes the step; a panic fails only that step.
    pub(crate) fn run_each<F>(&self, steps: Vec<ResidentStep>, op: F)
    where
        F: Fn(&ResidentStep) -> Result<RamData, ResidentTaskError>,
    {
        for mut step in steps {
            let kind = step.step.node.operation.kind();
            let outcome = catch_unwind(AssertUnwindSafe(|| op(&step))).unwrap_or_else(|payload| {
                Err(op_error(self.device, kind, panic_reason(payload.as_ref())))
            });
            self.close(&mut step, outcome);
        }
    }
}
