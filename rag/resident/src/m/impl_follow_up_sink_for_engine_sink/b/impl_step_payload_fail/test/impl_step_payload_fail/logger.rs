#[cfg(test)]
use crate::m::impl_follow_up_sink_for_engine_sink::b::impl_step_payload_fail::impl_step_payload_fail::tests::capture_logger::CaptureLogger;
use std::sync::Mutex;
use std::vec::Vec;

pub(crate) static LOGGER: CaptureLogger = CaptureLogger {
    records: Mutex::new(Vec::new()),
};
