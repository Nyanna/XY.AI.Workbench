use crate::g::chain_input::ChainInput;
use crate::h::op_meta::OpMeta;
use crate::h::planned_operation::PlannedOperation;
use crate::f::step_output::StepOutput;
use crate::i::step_payload::StepPayload;

/// Payload of an operations-queue step: the chain step of the reference path.
pub(crate) type EnginePayload<D, E> = StepPayload<
    OpMeta,
    PlannedOperation,
    ChainInput,
    StepOutput,
    D,
    E,
>;
