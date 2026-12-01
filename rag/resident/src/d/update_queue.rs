use crate::a::entry_id::EntryId;
use crate::c::update::Update;
use crate::c::warning::Warning;
use std::collections::BTreeMap;
use std::default::Default;
use std::sync::Mutex;
use std::vec::Vec;

/// Pending slot updates, one per entry (the latest wins).
#[derive(Debug, Default)]
pub(crate) struct UpdateQueue {
    pub(crate) pending: Mutex<BTreeMap<EntryId, Update>>,
    pub(crate) warnings: Mutex<Vec<Warning>>,
}

#[cfg(test)]
#[path = "test/update_queue.rs"]
mod tests;
