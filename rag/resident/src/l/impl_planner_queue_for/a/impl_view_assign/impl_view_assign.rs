use crate::a::execution_environment::ExecutionEnvironment::CpuOnly;
use crate::a::execution_environment::ExecutionEnvironment::GpuOnly;
use crate::a::queue_kind::QueueKind::Cpu;
use crate::a::queue_kind::QueueKind::Gpu;
use crate::a::queue_kind::QueueKind::Shared;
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
    if environment == GpuOnly {
        &[Gpu]
    } else if environment == CpuOnly {
        &[Cpu]
    } else {
        &[Shared, Gpu, Cpu]
    }
}
