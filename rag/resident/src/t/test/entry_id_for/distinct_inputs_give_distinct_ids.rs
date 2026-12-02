use crate::t::entry_id_for::entry_id_for;
use std::collections::HashSet;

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
