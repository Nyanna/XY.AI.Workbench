use crate::g::chain_input::ChainInput;
use crate::h::op_meta::OpMeta;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_planner_builder_subengine::tests::planned::Planned;
use crate::b::planned_op::PlannedOp;
use crate::h::planned_operation::PlannedOperation;
use crate::a::queue_kind::QueueKind;
use crate::f::step_output::StepOutput;
use crate::i::step_payload::StepPayload;
use crate::g::task_spec::TaskSpec;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_planner_builder_subengine::tests::chain_metas::chain_metas;
use std::iter::Iterator;
use std::vec::Vec;

pub(crate) fn queues(op: &Planned) -> Vec<QueueKind> {
    chain_metas(op).iter().map(|m| m.queue).collect()
}
