use crate::a::device_kind::DeviceKind;
use crate::a::execution_environment::ExecutionEnvironment;

#[test]
fn environment_accepts() {
    assert!(ExecutionEnvironment::Any.accepts(DeviceKind::Cpu));
    assert!(ExecutionEnvironment::Any.accepts(DeviceKind::Gpu));
    assert!(ExecutionEnvironment::CpuOnly.accepts(DeviceKind::Cpu));
    assert!(! ExecutionEnvironment::CpuOnly.accepts(DeviceKind::Gpu));
    assert!(ExecutionEnvironment::GpuOnly.accepts(DeviceKind::Gpu));
    assert!(! ExecutionEnvironment::GpuOnly.accepts(DeviceKind::Cpu));
}
