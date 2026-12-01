use std::option::Option;
use std::string::String;
use std::sync::atomic::AtomicUsize;
use std::vec::Vec;

pub(crate) struct MockIndexOpen {
    pub(crate) ids: Vec<(u64, u64)>,
    pub(crate) decodes: AtomicUsize,
    pub(crate) fail_batch_start: Option<u64>,
    pub(crate) verify_err: Option<String>,
    pub(crate) stored_max: Option<u64>,
}
