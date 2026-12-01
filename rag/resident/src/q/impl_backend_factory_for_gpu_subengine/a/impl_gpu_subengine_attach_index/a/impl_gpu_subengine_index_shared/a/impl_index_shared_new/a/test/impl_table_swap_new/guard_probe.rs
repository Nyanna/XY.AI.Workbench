use crate::a::epoch::Epoch;
use crate::g::table_swap::TableSwap;
use std::sync::Arc;
use std::sync::Mutex;
use std::vec::Vec;

pub(crate) struct GuardProbe {
    pub(crate) swap: Arc<TableSwap>,
    pub(crate) seen_min: Mutex<Vec<Epoch>>,
}
