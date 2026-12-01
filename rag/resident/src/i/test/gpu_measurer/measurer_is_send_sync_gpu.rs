use crate::i::gpu_measurer::GpuMeasurer;
use std::marker::Send;
use std::marker::Sync;

#[test]
fn measurer_is_send_syncGpu() {
    fn assert_send_sync<T: Send + Sync>() {}
    assert_send_sync::<GpuMeasurer<8>>();
}
