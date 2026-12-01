use crate::f::entry_address::EntryAddress;
use crate::a::epoch::Epoch;
use std::clone::Clone;
use std::sync::Arc;
use std::vec::Vec;

/// Copy-on-write map with an epoch; a clone is a stable snapshot.
#[derive(Clone)]
pub(crate) struct AddressMap {
    pub(crate) epoch: Epoch,
    pub(crate) segments: Arc<Vec<EntryAddress>>,
}
