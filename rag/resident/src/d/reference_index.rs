use crate::a::d_type_d::DTypeD;
use crate::c::entries::Entries;
use crate::a::stamp_counter::StampCounter;
use crate::b::stamp_signal::StampSignal;
use std::sync::Arc;
use std::sync::Mutex;
use std::sync::RwLock;

/// In-memory `Index` implementation that stores bytes unchanged.
pub(crate) struct ReferenceIndex {
    pub(crate) dtype: DTypeD,
    pub(crate) entries: RwLock<Entries>,
    pub(crate) writer: Mutex<()>,
    pub(crate) counter: StampCounter,
    pub(crate) signal: Arc<StampSignal>,
}

#[cfg(test)]
#[path = "test/reference_index.rs"]
mod tests;
