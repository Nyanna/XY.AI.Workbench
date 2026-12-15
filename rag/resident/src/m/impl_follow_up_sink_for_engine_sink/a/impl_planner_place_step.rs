use crate::h::op_meta::OpMeta;
use crate::c::plan_error::PlanError;
use crate::h::planned_operation::PlannedOperation;
use crate::k::planner::Planner;
use crate::a::queue_kind::QueueKind;
use crate::e::resource_requirements::ResourceRequirements;
use crate::a::task_id::TaskId;
use crate::h::view::View;
use crate::i::make_meta::make_meta::make_meta;
use crate::j::materialize_flag::materialize_flag;
use std::option::Option;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use crate::c::plan_error::PlanError::NotStarted;
use std::iter::once;

impl<D, T, E, V> Planner<D, T, E, V> {
    /// Placement of one step created at run time. Announces the resource; never blocks and
    /// never activates.
    pub(crate) fn place_step(
        &self,
        task_id: TaskId,
        priority: i32,
        op: &PlannedOperation,
        next: Option<&PlannedOperation>,
    ) -> Result<OpMeta, PlanError> {
        let view = self.view();
        if !view.started {
            return Err(NotStarted);
        }
        let queue = Self::queue_for(&view, op)?;
        let meta = make_meta(task_id, priority, queue, op, materialize_flag(op, next));
        view.announce(once((queue, meta.resource())));
        Ok(meta)
    }
}
