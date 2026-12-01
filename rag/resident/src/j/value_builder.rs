use crate::b::batch_info::BatchInfo;
use crate::i::plan_step::PlanStep;
use crate::f::task::Task;
use crate::g::task_spec::TaskSpec;
use std::marker::Send;
use std::marker::Sync;
use std::option::Option;

/// Turns the planned chain into the payload of its first step; the payload carries the other
/// steps.
pub(crate) trait ValueBuilder<D, T, E, V>: Send + Sync {
    /// Also returns the batch information of the first step's payload (`None`: not batchable).
    fn build(
        &self,
        task: &Task<D, T, E>,
        data: D,
        spec: &TaskSpec,
        steps: &[PlanStep],
    ) -> (V, Option<BatchInfo>);
}
