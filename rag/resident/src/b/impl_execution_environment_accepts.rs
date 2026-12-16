use crate::a::device_kind::DeviceKind;
use crate::a::execution_environment::ExecutionEnvironment;

impl ExecutionEnvironment {
    pub(crate) fn accepts(&self, kind: DeviceKind) -> bool {
        match self {
            ExecutionEnvironment::Any => true,
            ExecutionEnvironment::CpuOnly => matches!(kind, DeviceKind::Cpu),
            ExecutionEnvironment::GpuOnly => matches!(kind, DeviceKind::Gpu),
        }
    }
}

#[cfg(test)]
#[path = "test/impl_execution_environment_accepts.rs"]
mod tests;
