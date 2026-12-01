use crate::a::entry_id::EntryId;
use crate::b::payload_index::PayloadIndex;
use crate::a::stamp::Stamp;
use std::collections::BTreeMap;

pub(crate) type Entries = BTreeMap<EntryId, (Stamp, PayloadIndex)>;
