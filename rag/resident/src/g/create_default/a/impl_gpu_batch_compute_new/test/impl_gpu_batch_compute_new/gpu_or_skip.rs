use crate::a::compute_error::ComputeError;
use crate::e::gpu_batch_compute::GpuBatchCompute;
use std::option::Option::None;
use std::option::Option::Some;
use std::option::Option;
use std::result::Result::Err;
use std::result::Result::Ok;

pub(crate) fn gpu_or_skip() -> Option<GpuBatchCompute> {
        match GpuBatchCompute::new() {
            Ok(g) => Some(g),
            Err(e) => {
                assert!(matches!(e, ComputeError::GpuUnavailable(_)));
                eprintln!("no usable GPU, skipping: {e}");
                None
            }
        }
    }
