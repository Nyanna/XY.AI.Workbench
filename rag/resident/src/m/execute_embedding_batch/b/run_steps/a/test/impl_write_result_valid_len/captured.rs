use crate::m::execute_embedding_batch::b::run_steps::a::impl_write_result_valid_len::tests::capture::CAPTURE;
use crate::m::execute_embedding_batch::b::run_steps::a::impl_write_result_valid_len::tests::capture_struct::Capture;
use std::iter::Iterator;

pub(crate) fn captured(capacity: u64) -> usize {
    let needle = format!("capacity {capacity},");
    CAPTURE.records.lock().unwrap().iter().filter(|m| m.contains(&needle)).count()
}
