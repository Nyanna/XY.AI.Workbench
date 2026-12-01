use crate::h::attached_index::AttachedIndex;
use crate::a::index_id::IndexId;
use std::collections::HashMap;
use std::default::Default;
use std::sync::Arc;
use std::sync::Mutex;

/// Registry of the attached indexes. It is not a slot manager and keeps no copy of index data.
#[derive(Default)]
pub(crate) struct CpuManager {
    pub(crate) attached: Mutex<HashMap<IndexId, Arc<AttachedIndex>>>,
}
