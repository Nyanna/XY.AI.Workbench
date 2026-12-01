use crate::c::capability_set::CapabilitySet;
use crate::g::engine_view::EngineView;
use crate::a::queue_kind::QueueKind;
use crate::a::resource_kind::ResourceKind;
use crate::e::resource_requirements::ResourceRequirements;
use crate::h::view::View;
use std::iter::Iterator;

impl View {
    pub(crate) fn compatible(&self, queue: QueueKind, resource: &ResourceRequirements) -> bool {
        let satisfied = self
            .queue_capabilities
            .get(&queue)
            .is_some_and(|caps| caps.satisfies(resource.capabilities()));
        satisfied && self.targets(queue, resource.kind()).next().is_some()
    }
}
