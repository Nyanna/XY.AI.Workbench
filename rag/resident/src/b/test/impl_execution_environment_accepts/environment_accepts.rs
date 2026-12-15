use crate::a::device_kind::DeviceKind;
use crate::a::execution_environment::ExecutionEnvironment;

#[test]
fn environment_accepts() {
    assert!(ExecutionEnvironment::Any.accepts(DeviceKind::CpuKind));
    assert!(ExecutionEnvironment::Any.accepts(DeviceKind::GpuKind));
    assert!(ExecutionEnvironment::CpuOnly.accepts(DeviceKind::CpuKind));
    assert!(! ExecutionEnvironment::CpuOnly.accepts(DeviceKind::GpuKind));
    assert!(ExecutionEnvironment::GpuOnly.accepts(DeviceKind::GpuKind));
    assert!(! ExecutionEnvironment::GpuOnly.accepts(DeviceKind::CpuKind));
}
