use crate::h::op_meta::OpMeta;
use crate::c::plan_error::PlanError;
use crate::b::planned_op::PlannedOp;
use crate::k::planner::Planner;
use crate::l::planner_handle::PlannerHandle;
use crate::f::task::Task;
use crate::g::task_planner::TaskPlanner;
use std::result::Result;
use std::vec::Vec;

impl<D, T, E, V> TaskPlanner<D, T, E, OpMeta, V> for PlannerHandle<D, T, E, V> {
    type Error = PlanError;

    fn expand(
        &self,
        task: &Task<D, T, E>,
    ) -> Result<Vec<PlannedOp<OpMeta, V>>, PlanError> {
        self.0.expand(task)
    }
}
