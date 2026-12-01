#[cfg(test)]
use crate::m::execute_embedding_batch::a::impl_write_result_valid_len::tests::capture_struct::Capture;
use std::cmp::PartialEq;
use std::cmp::PartialOrd;
use std::string::ToString;

impl log::Log for Capture {
    fn enabled(&self, metadata: &log::Metadata) -> bool {
        metadata.level() <= log::Level::Warn
    }

    fn flush(&self) {}

    fn log(&self, record: &log::Record) {
        if record.level() == log::Level::Warn {
            self.records.lock().unwrap().push(record.args().to_string());
        }
    }
}
