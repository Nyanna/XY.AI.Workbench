use super::line_delta;
use crate::layers::resident::backend::Delta;

#[test]
fn positional_edits_coalesce_adjacent_changes_without_touching_other_lines() {
    let delta = line_delta("a\nb\nc\nd\ne\nf", "a\nB\nC\nd\nE\nf");
    assert_eq!(delta.remove, [2..4, 5..6]);
    assert_eq!(delta.add, delta.remove);
    assert_eq!(line_delta("a\n", "a\n"), Delta::default());
}

#[test]
fn insertion_and_deletion_invalidate_both_suffixes_at_first_change() {
    let old = "a\nb\nc\nd";
    let new = "a\ninserted\nb\nc\nd";
    assert_eq!(line_delta(old, new), Delta { remove: vec![2..5], add: vec![2..6] });
    assert_eq!(line_delta(new, old), Delta { remove: vec![2..6], add: vec![2..5] });
    assert_eq!(line_delta("a\n", "a\nb"), Delta { remove: vec![], add: vec![2..3] });
    assert_eq!(line_delta("a\nb", "a\n"), Delta { remove: vec![2..3], add: vec![] });
}
