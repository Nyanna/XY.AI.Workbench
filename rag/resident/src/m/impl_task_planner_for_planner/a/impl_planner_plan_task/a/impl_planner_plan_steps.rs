use crate::h::op_meta::OpMeta;
use crate::c::plan_error::PlanError;
use crate::i::plan_step::PlanStep;
use crate::h::planned_operation::PlannedOperation;
use crate::k::planner::Planner;
use crate::a::queue_kind::QueueKind;
use crate::a::task_id::TaskId;
use crate::h::view::View;
use crate::i::make_meta::make_meta::make_meta;
use crate::j::materialize_flag::materialize_flag;
use std::iter::IntoIterator;
use std::iter::Iterator;
use std::ops::Index;
use std::result::Result::Ok;
use std::result::Result;
use std::vec::Vec;

impl<D, T, E, V> Planner<D, T, E, V> {
    pub(crate) fn plan_steps(
        view: &View,
        chain: Vec<PlannedOperation>,
        task_id: TaskId,
        priority: i32,
    ) -> Result<Vec<PlanStep>, PlanError> {
        let flags: Vec<bool> = (0..chain.len())
            .map(|i| materialize_flag(&chain[i], chain.get(i + 1)))
            .collect();
        let mut steps = Vec::with_capacity(chain.len());
        for (planned, materialize) in chain.into_iter().zip(flags) {
            let queue = Self::queue_for(view, &planned)?;
            steps
                .push(PlanStep {
                    meta: make_meta(task_id, priority, queue, &planned, materialize),
                    planned,
                });
        }
        Ok(steps)
    }
}
