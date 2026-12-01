use crate::a::raw_buf::RawBuf;
use std::sync::Mutex;

pub(crate) struct ArenaBuf {
    pub(crate) capacity: u64,
    pub(crate) data: Mutex<RawBuf>,
}
