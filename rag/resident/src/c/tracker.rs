use crate::a::reader_id::ReaderId;
use crate::b::reader_state::ReaderState;
use std::collections::HashMap;

pub(crate) struct Tracker {
    pub(crate) readers: HashMap<ReaderId, ReaderState>,
    pub(crate) next_id: u32,
}
