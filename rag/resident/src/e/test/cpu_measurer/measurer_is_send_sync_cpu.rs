use crate::e::cpu_measurer::CpuMeasurer;
use std::marker::Send;
use std::marker::Sync;

#[test]
fn measurer_is_send_syncCpu() {
    fn assert_send_sync<T: Send + Sync>() {}
    assert_send_sync::<CpuMeasurer>();
}
