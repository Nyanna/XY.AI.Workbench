use std::option::Option;
use std::vec::Vec;

pub(crate) struct MockDecoder {
    pub(crate) ids: Vec<(u64, u64)>,
    pub(crate) stored_max: Option<u64>,
    pub(crate) short_vector_id: Option<u64>,
    pub(crate) fail_rows: bool,
}
