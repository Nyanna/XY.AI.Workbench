use crate::a::adapter_error::AdapterError;
use crate::a::compute_error::ComputeError;
use crate::b::backend_batch::backendBatch;
use std::convert::From;

impl From<AdapterError> for ComputeError {
    fn from(e: AdapterError) -> Self {
            backendBatch(e)
        }
}
