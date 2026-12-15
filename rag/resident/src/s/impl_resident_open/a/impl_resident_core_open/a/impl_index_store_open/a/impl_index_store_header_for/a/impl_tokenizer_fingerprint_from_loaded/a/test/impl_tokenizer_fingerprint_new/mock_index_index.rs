use crate::a::access_method::AccessMethod;
use crate::b::byte_range::ByteRange;
use crate::b::index_error::IndexError;
use crate::b::stamp_signal::StampSignal;
use std::collections::HashMap;
use std::option::Option;
use std::result::Result;
use std::sync::Arc;
use std::sync::Mutex;
use std::vec::Vec;

pub(crate) struct MockIndexIndex {
    pub(crate) entries: HashMap<u64, (Vec<u8>, Vec<u8>)>,
    pub(crate) methods: Vec<AccessMethod>,
    pub(crate) ranges: Result<Vec<ByteRange>, IndexError>,
    pub(crate) panic_on: Option<u64>,
    pub(crate) reads: Mutex<Vec<u64>>,
    pub(crate) range_calls: Mutex<Vec<(u64, u64)>>,
    pub(crate) signal: Arc<StampSignal>,
}
