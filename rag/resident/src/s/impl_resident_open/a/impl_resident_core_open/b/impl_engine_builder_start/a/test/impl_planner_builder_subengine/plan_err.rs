use crate::g::chain_input::ChainInput;
use crate::h::op_meta::OpMeta;
use crate::c::plan_error::PlanError;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_planner_builder_subengine::tests::planned::Planned;
use crate::b::planned_op::PlannedOp;
use crate::h::planned_operation::PlannedOperation;
use crate::f::step_output::StepOutput;
use crate::i::step_payload::StepPayload;
use crate::g::task_spec::TaskSpec;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::vec::Vec;

pub(crate) fn plan_err(result: Result<Vec<Planned>, PlanError>) -> PlanError {
    match result {
        Ok(_) => panic!("expected a planning error"),
        Err(e) => e,
    }
}
