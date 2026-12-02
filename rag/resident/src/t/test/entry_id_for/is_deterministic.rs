use crate::t::entry_id_for::entry_id_for;

#[test]
fn is_deterministic() {
    assert_eq!(entry_id_for("docs", "a/b.rs", 3), entry_id_for("docs", "a/b.rs", 3));
}
