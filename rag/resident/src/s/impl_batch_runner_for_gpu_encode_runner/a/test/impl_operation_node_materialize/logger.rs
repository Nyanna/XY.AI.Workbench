#[cfg(test)]
use crate::s::impl_batch_runner_for_gpu_encode_runner::a::impl_operation_node_materialize::tests::capture_logger::CaptureLogger;
use std::sync::Mutex;
use std::vec::Vec;

pub(crate) static LOGGER: CaptureLogger = CaptureLogger {
    records: Mutex::new(Vec::new()),
};
