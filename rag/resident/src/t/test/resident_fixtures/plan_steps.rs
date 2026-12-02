use crate::a::queue_kind::QueueKind;
use crate::a::task_id::TaskId;
use crate::c::capability_set::CapabilitySet;
use crate::d::model_descriptors::ModelDescriptors;
use crate::i::make_meta::make_meta::make_meta;
use crate::i::plan_step::PlanStep;
use crate::j::impl_expander_for_standard_expander::a::expand::expand::expand;
use crate::j::materialize_flag::materialize_flag;
use crate::t::resident_fixtures::e5_descriptor::e5_descriptor;
use crate::t::resident_task::ResidentTask;

/// Plan steps as the planner derives them from the standard expansion of `task`.
pub(crate) fn plan_steps(task: &ResidentTask, id: TaskId) -> Vec<PlanStep> {
    let descriptor = e5_descriptor();
    let mut models = ModelDescriptors::new();
    models.insert(descriptor.model_id.clone(), descriptor);
    let chain = expand(&task.spec(), &models, &CapabilitySet::new(), None).unwrap();
    chain
        .iter()
        .enumerate()
        .map(|(i, op)| PlanStep {
            meta: make_meta(id, 3, QueueKind::Cpu, op, materialize_flag(op, chain.get(i + 1))),
            planned: op.clone(),
        })
        .collect()
}
