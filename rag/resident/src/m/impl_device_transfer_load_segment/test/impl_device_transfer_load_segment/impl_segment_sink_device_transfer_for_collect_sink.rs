use crate::m::impl_device_transfer_load_segment::impl_device_transfer_load_segment::tests::collect_sink::CollectSink;
use crate::c::loaded_segment_device_transfer::LoadedSegmentDeviceTransfer;
use crate::d::segment_sink_device_transfer::SegmentSinkDeviceTransfer;
use crate::a::sink_error::SinkError;
use std::convert::Into;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::sync::atomic::Ordering;
use std::sync::atomic::Ordering::SeqCst;

impl SegmentSinkDeviceTransfer for CollectSink {
    fn accept(&self, segment: LoadedSegmentDeviceTransfer) -> Result<(), SinkError> {
        if self.fail.load(SeqCst) {
            return Err(SinkError("refused".into()));
        }
        self.segments.lock().unwrap().push(segment);
        Ok(())
    }
}
