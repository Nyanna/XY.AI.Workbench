use crate::f::ensure_report::EnsureReport;
use crate::e::gpu_manager_error::GpuManagerError;
use crate::h::loaded_queue::LoadedQueue;
use crate::g::loaded_segment_types::LoadedSegmentTypes;
#[cfg(test)]
use crate::h::loaded_queue::tests::assert_send_sync_types::assert_send_syncTypes;

#[test]
fn types_are_thread_safe() {
    assert_send_syncTypes::<GpuManagerError>();
    assert_send_syncTypes::<LoadedQueue>();
    assert_send_syncTypes::<LoadedSegmentTypes>();
    assert_send_syncTypes::<EnsureReport>();
}
