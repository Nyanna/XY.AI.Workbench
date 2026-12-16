use crate::m::execute_embedding_batch::b::run_steps::a::impl_write_result_valid_len::tests::capture_struct::Capture;
use std::sync::Mutex;
use std::vec::Vec;

pub(crate) static CAPTURE: Capture = Capture {
    records: Mutex::new(Vec::new()),
};
