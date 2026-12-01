use crate::a::cpu_state::CpuState;
use crate::b::gpu_state_device::GpuStateDevice;
use crate::b::mock_state::MockState;
use std::sync::Arc;

#[derive(Debug)]
pub(crate) enum InnerDevice {
    Cpu(Arc<CpuState>),
    Gpu(GpuStateDevice),
    Mock(Arc<MockState>),
}
