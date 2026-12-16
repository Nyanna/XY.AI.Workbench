use crate::a::chunk_meta::ChunkMeta;
use crate::a::entry_id::EntryId;
use crate::a::index_id::IndexId;
use crate::b::index_write_request::IndexWriteRequest;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::chunk_meta_for::chunk_meta_for;
use std::convert::Into;
use std::iter::Iterator;
use std::string::String;
use std::string::ToString;
use std::vec::Vec;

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
