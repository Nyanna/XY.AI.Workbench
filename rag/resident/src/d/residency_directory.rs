use crate::a::entry_id::EntryId;
use crate::c::resident_reconcile::ResidentReconcile;
use std::collections::BTreeMap;
use std::default::Default;
use std::sync::Mutex;

#[derive(Debug, Default)]
pub(crate) struct ResidencyDirectory {
    pub(crate) map: Mutex<BTreeMap<EntryId, ResidentReconcile>>,
}
