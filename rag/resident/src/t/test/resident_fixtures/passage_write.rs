use crate::a::entry_id::EntryId;
use crate::a::index_id::IndexId;
use crate::t::index_write_request::IndexWriteRequest;
use crate::t::resident_fixtures::chunk_meta_for::chunk_meta_for;

/// Three passages, their write request into index `docs` and their entry ids; the passage about
/// Rust is the second one.
pub(crate) fn passage_write() -> (Vec<String>, IndexWriteRequest, Vec<EntryId>) {
    let passages = vec![
        "Bananas are yellow fruits that grow in tropical regions.".to_string(),
        "Rust is a systems programming language focused on memory safety.".to_string(),
        "Paris is the capital and largest city of France.".to_string(),
    ];
    let entries: Vec<_> = (0..3).map(chunk_meta_for).collect();
    let request = IndexWriteRequest {
        index: IndexId("docs".into()),
        entries: entries.iter().map(|(id, meta)| (*id, meta.encode())).collect(),
    };
    (passages, request, entries.iter().map(|(id, _)| *id).collect())
}
