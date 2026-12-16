use crate::a::entry_id::EntryId;
use crate::d::reference_index::ReferenceIndex;
use std::collections::BTreeSet;
use std::sync::Mutex;

pub(crate) struct FlakyIndex {
    pub(crate) inner: ReferenceIndex,
    pub(crate) failing: Mutex<BTreeSet<EntryId>>,
}
