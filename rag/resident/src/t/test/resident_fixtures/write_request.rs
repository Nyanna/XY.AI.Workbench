use crate::a::entry_id::EntryId;
use crate::a::index_id::IndexId;
use crate::t::index_write_request::IndexWriteRequest;

/// Request with `n` entries whose meta names the entry.
pub(crate) fn write_request(n: u64) -> IndexWriteRequest {
    IndexWriteRequest {
        index: IndexId("docs".into()),
        entries: (0..n).map(|i| (EntryId(100 + i), format!("entry-{i}").into_bytes())).collect(),
    }
}
