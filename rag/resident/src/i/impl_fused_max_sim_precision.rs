use crate::f::batch_executor::BatchExecutor;
use crate::a::d_type_d::DTypeD;
use crate::h::fused_max_sim::FusedMaxSim;

impl<E: BatchExecutor> FusedMaxSim<E> {
    fn precision(&self) -> DTypeD {
        self.precision
    }
}
