use crate::h::op_meta::OpMeta;
#[cfg(test)]
use crate::r::impl_engine_builder_start::a::impl_planner_builder_subengine::tests::payload_planner::PayloadPlanner;
use crate::b::planned_op::PlannedOp;

pub(crate) type Planned = PlannedOp<OpMeta, PayloadPlanner>;
