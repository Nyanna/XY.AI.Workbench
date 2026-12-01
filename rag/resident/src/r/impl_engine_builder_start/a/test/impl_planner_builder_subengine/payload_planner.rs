use crate::g::chain_input::ChainInput;
use crate::h::op_meta::OpMeta;
use crate::h::planned_operation::PlannedOperation;
use crate::f::step_output::StepOutput;
use crate::i::step_payload::StepPayload;
use crate::g::task_spec::TaskSpec;
use std::string::String;

pub(crate) type PayloadPlanner = StepPayload<
    OpMeta,
    PlannedOperation,
    ChainInput,
    StepOutput,
    TaskSpec,
    String,
>;
