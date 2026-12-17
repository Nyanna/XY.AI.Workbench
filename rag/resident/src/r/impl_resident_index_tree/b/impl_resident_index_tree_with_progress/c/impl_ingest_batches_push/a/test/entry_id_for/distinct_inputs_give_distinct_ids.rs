use crate::a::entry_id::EntryId;
use crate::r::impl_resident_index_tree::b::impl_resident_index_tree_with_progress::c::impl_ingest_batches_push::a::entry_id_for::entry_id_for;
use std::collections::HashSet;
use std::iter::IntoIterator;
use std::iter::Iterator;

#[test]
fn distinct_inputs_give_distinct_ids() {
    let ids: HashSet<_> = [
        entry_id_for("docs", "a/b.rs", 0),
        entry_id_for("docs", "a/b.rs", 1),
        entry_id_for("code", "a/b.rs", 0),
        entry_id_for("docs", "a/c.rs", 0),
        entry_id_for("doc", "sa/b.rs", 0),
        entry_id_for("", "", 0),
    ]
    .into_iter()
    .collect();
    assert_eq!(ids.len(), 6);
}
