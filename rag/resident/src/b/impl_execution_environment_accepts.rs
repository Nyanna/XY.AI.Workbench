use crate::a::device_kind::DeviceKind;
use crate::a::execution_environment::ExecutionEnvironment;
use crate::a::execution_environment::ExecutionEnvironment::Any;
use crate::a::execution_environment::ExecutionEnvironment::CpuOnly;
use crate::a::execution_environment::ExecutionEnvironment::GpuOnly;

impl ExecutionEnvironment {
    pub(crate) fn accepts(&self, kind: DeviceKind) -> bool {
        match self {
            Any => true,
            CpuOnly => matches!(kind, DeviceKind::CpuKind),
            GpuOnly => matches!(kind, DeviceKind::GpuKind),
        }
    }
}

#[cfg(test)]
#[path = "test/impl_execution_environment_accepts.rs"]
mod tests;
