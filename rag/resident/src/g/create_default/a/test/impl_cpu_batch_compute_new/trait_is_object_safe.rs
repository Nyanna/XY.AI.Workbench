use crate::b::batch_compute::BatchCompute;
use crate::a::cpu_batch_compute::CpuBatchCompute;
use crate::a::device_kind::DeviceKind;
use std::boxed::Box;
use std::default::Default;
use std::sync::Arc;

#[test]
fn trait_is_object_safe() {
    let boxed: Box<dyn BatchCompute> = Box::new(CpuBatchCompute::new());
    let arc: Arc<dyn BatchCompute> = Arc::new(CpuBatchCompute::default());
    assert_eq!(boxed.kind(), DeviceKind::CpuKind);
    assert_eq!(arc.kind(), DeviceKind::CpuKind);
}
