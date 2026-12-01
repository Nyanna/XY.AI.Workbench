use crate::i::device_transfer::DeviceTransfer;
use crate::e::device_transfer_error::DeviceTransferError;
use crate::e::index_arena_source::IndexArenaSource;
use crate::c::loaded_segment_device_transfer::LoadedSegmentDeviceTransfer;
use crate::d::segment_sink_device_transfer::SegmentSinkDeviceTransfer;
use crate::a::transfer_config::TransferConfig;
#[cfg(test)]
use crate::i::device_transfer::tests::assert_send_sync_device::assert_send_syncDevice;
use std::sync::Arc;

#[test]
fn types_are_send_syncDevice() {
    assert_send_syncDevice::<DeviceTransfer>();
    assert_send_syncDevice::<LoadedSegmentDeviceTransfer>();
    assert_send_syncDevice::<DeviceTransferError>();
    assert_send_syncDevice::<TransferConfig>();
    assert_send_syncDevice::<Arc<dyn IndexArenaSource>>();
    assert_send_syncDevice::<Arc<dyn SegmentSinkDeviceTransfer>>();
}
