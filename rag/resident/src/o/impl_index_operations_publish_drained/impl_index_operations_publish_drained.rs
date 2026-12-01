use crate::m::gpu_manager::GpuManager;
use crate::e::gpu_manager_error::GpuManagerError;
use crate::a::index_op_error::IndexOpError;
use crate::n::index_operations::IndexOperations;
use crate::h::loaded_queue::LoadedQueue;
use crate::g::loaded_segment_types::LoadedSegmentTypes;
use crate::b::publish_report::PublishReport;
use crate::a::segment_id::SegmentId;
use log::warn;
use std::convert::Into;
use std::option::Option::None;
use std::option::Option::Some;
use std::result::Result::Err;
use std::result::Result::Ok;

impl IndexOperations {
    pub(crate) fn publish_drained(&self) -> PublishReport {
        let mut report = PublishReport {
            published: 0,
            first_error: None,
        };
        for segment in self.queue.drain() {
            match self.gpu.publish_segment(segment) {
                Ok(_) => report.published += 1,
                Err(e) => {
                    warn!("index_ops: segment not published: {e}");
                    if report.first_error.is_none() {
                        report.first_error = Some(e.into());
                    }
                }
            }
        }
        report
    }
}
