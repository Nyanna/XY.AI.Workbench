use crate::a::execution_environment::ExecutionEnvironment;
use crate::a::queue_kind::QueueKind;
use crate::a::execution_environment::ExecutionEnvironment::CpuOnly;
use crate::a::execution_environment::ExecutionEnvironment::GpuOnly;
use crate::a::queue_kind::QueueKind::Cpu;
use crate::a::queue_kind::QueueKind::Gpu;
use crate::a::queue_kind::QueueKind::Shared;
use std::cmp::PartialEq;

pub(crate) fn candidate_queues(environment: ExecutionEnvironment) -> &'static [QueueKind] {
    if environment == GpuOnly {
        &[Gpu]
    } else if environment == CpuOnly {
        &[Cpu]
    } else {
        &[Shared, Gpu, Cpu]
    }
}
