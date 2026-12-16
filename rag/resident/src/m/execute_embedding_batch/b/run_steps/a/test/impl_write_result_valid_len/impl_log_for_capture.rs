use crate::m::execute_embedding_batch::b::run_steps::a::impl_write_result_valid_len::tests::capture_struct::Capture;
use log::Level::Warn;
use log::Log;
use log::Metadata;
use log::Record;
use std::cmp::PartialEq;
use std::cmp::PartialOrd;
use std::string::ToString;

impl Log for Capture {
    fn enabled(&self, metadata: &Metadata) -> bool {
        metadata.level() <= Warn
    }

    fn flush(&self) {}

    fn log(&self, record: &Record) {
        if record.level() == Warn {
            self.records.lock().unwrap().push(record.args().to_string());
        }
    }
}
