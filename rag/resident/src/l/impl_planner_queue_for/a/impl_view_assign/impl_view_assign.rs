use crate::a::execution_environment::ExecutionEnvironment;
use crate::a::queue_kind::QueueKind;
use crate::e::resource_requirements::ResourceRequirements;
use crate::h::view::View;
use std::cmp::PartialEq;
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

pub(crate) fn candidate_queues(environment: ExecutionEnvironment) -> &'static [QueueKind] {
    if environment == ExecutionEnvironment::GpuOnly {
        &[QueueKind::Gpu]
    } else if environment == ExecutionEnvironment::CpuOnly {
        &[QueueKind::Cpu]
    } else {
        &[QueueKind::Shared, QueueKind::Gpu, QueueKind::Cpu]
    }
}
