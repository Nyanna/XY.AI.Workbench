use crate::s::impl_batch_runner_for_gpu_encode_runner::a::impl_operation_node_materialize::tests::capture_logger::CaptureLogger;
use std::string::ToString;
use log::Log;
use log::Metadata;
use log::Record;

impl Log for CaptureLogger {
    fn enabled(&self, _: &Metadata) -> bool {
        true
    }

    fn flush(&self) {}

    fn log(&self, record: &Record) {
        self.records.lock().unwrap().push((record.level(), record.args().to_string()));
    }
}
