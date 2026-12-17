use crate::a::entry_id::EntryId;
use crate::r::impl_resident_index_tree::b::impl_resident_index_tree_with_progress::c::impl_ingest_batches_push::a::entry_id_for::entry_id_for;
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_index_store_open::a::impl_index_store_header_for::a::impl_tokenizer_fingerprint_from_loaded::a::fnv1a64_fn::fnv1a64;
use std::vec::Vec;

#[test]
fn follows_documented_layout() {
    let mut input = Vec::new();
    input.extend_from_slice(&4u64.to_le_bytes());
    input.extend_from_slice(b"docs");
    input.extend_from_slice(&6u64.to_le_bytes());
    input.extend_from_slice(b"a/b.rs");
    input.extend_from_slice(&7u32.to_le_bytes());
    assert_eq!(entry_id_for("docs", "a/b.rs", 7).0, fnv1a64(&input));
}
