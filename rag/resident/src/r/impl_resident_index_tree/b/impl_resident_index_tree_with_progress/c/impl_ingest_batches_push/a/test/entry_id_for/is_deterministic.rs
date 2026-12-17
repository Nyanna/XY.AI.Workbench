use crate::a::entry_id::EntryId;
use crate::r::impl_resident_index_tree::b::impl_resident_index_tree_with_progress::c::impl_ingest_batches_push::a::entry_id_for::entry_id_for;

#[test]
fn is_deterministic() {
    assert_eq!(entry_id_for("docs", "a/b.rs", 3), entry_id_for("docs", "a/b.rs", 3));
}
