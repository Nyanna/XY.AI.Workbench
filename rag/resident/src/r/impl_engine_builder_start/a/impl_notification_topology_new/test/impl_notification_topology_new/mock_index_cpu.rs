use crate::b::stamp_signal::StampSignal;
use std::collections::HashMap;
use std::sync::Arc;
use std::vec::Vec;

pub(crate) struct MockIndexCpu {
    pub(crate) rows: HashMap<u64, Vec<u8>>,
    pub(crate) signal: Arc<StampSignal>,
}
