use crate::a::execution_environment::ExecutionEnvironment;
use crate::a::queue_kind::QueueKind;
use crate::e::resource_requirements::ResourceRequirements;
use crate::h::view::View;
use crate::l::impl_planner_queue_for::a::impl_view_assign::a::candidate_queues::candidate_queues;
use std::iter::Iterator;
use std::option::Option;

impl View {
    pub(crate) fn assign(&self, resource: &ResourceRequirements) -> Option<QueueKind> {
        candidate_queues(resource.environment())
            .iter()
            .copied()
            .find(|q| self.compatible(*q, resource))
    }
}
