use crate::c::capability_set::CapabilitySet;
use crate::b::expand_error_expander::ExpandErrorExpander;
use crate::b::idle_notification::IdleNotification;
use crate::c::model_descriptor::ModelDescriptor;
use crate::d::model_descriptors::ModelDescriptors;
use crate::h::op_meta::OpMeta;
use crate::i::plan_step::PlanStep;
use crate::h::planned_operation::PlannedOperation;
use crate::a::queue_kind::QueueKind;
use crate::c::resident_task::ResidentTask;
use crate::a::task_id::TaskId;
use crate::g::task_spec::TaskSpec;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::impl_gpu_subengine_load_model::tests::e5_descriptor::e5_descriptor;
use crate::j::impl_expander_for_standard_expander::a::expand::expand::expand;
use crate::i::make_meta::make_meta::make_meta;
use crate::j::materialize_flag::materialize_flag;
use std::clone::Clone;
use std::iter::Iterator;
use std::option::Option::None;
use std::vec::Vec;
use crate::a::queue_kind::QueueKind::Cpu;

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
            meta: make_meta(id, 3, Cpu, op, materialize_flag(op, chain.get(i + 1))),
            planned: op.clone(),
        })
        .collect()
}
