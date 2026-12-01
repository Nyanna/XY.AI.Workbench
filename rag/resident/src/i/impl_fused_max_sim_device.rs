use crate::f::batch_executor::BatchExecutor;
use crate::a::device_handle::DeviceHandle;
use crate::h::fused_max_sim::FusedMaxSim;

impl<E: BatchExecutor> FusedMaxSim<E> {
    fn device(&self) -> DeviceHandle {
        self.device
    }
}
