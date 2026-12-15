use crate::a::arena_kind::ArenaKind;
use crate::b::backend_error_memory::BackendErrorMemory;
use crate::m::impl_device_transfer_load_segment::impl_device_transfer_load_segment::tests::collect_sink::CollectSink;
use crate::i::device_transfer::DeviceTransfer;
use crate::e::device_transfer_error::DeviceTransferError;
use crate::a::entry_id::EntryId;
use crate::m::impl_device_transfer_load_segment::impl_device_transfer_load_segment::tests::fixture_device::FixtureDevice;
use crate::h::gpu_backend_gpu::GpuBackendGpu;
use crate::m::impl_device_transfer_load_segment::impl_device_transfer_load_segment::tests::mem_source::MemSource;
use crate::e::memory_backend::MemoryBackend;
use crate::a::sink_error::SinkError;
use crate::a::transfer_report::TransferReport;
use crate::m::impl_device_transfer_load_segment::impl_device_transfer_load_segment::tests::fixture_device_fn::fixtureDevice;
use crate::m::impl_device_transfer_load_segment::impl_device_transfer_load_segment::tests::ids_device::idsDevice;
use std::convert::Into;
use std::option::Option::Some;
use std::result::Result::Err;
use std::sync::atomic::Ordering;
use crate::a::arena_kind::ArenaKind::IndexSegments;
use std::sync::atomic::Ordering::SeqCst;

#[test]
fn sink_error_frees_region() {
    let source = MemSource::uniform(4, 32, true);
    let Some(f) = fixtureDevice(source, 2, 64) else { return };
    let before = f.backend.available(IndexSegments).unwrap();
    f.sink.fail.store(true, SeqCst);
    assert_eq!(
        f.transfer.load_segment_blocking(& idsDevice(0..4)),
        Err(DeviceTransferError::Sink(SinkError("refused".into())))
    );
    assert_eq!(f.backend.available(ArenaKind::IndexSegments).unwrap(), before);
}
