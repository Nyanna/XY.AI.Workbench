use crate::a::workspace::Workspace;

#[test]
fn workspace_reversed_becomes_empty_at_start() {
    let w = Workspace::new(9, 3);
    assert_eq!((w.start(), w.end(), w.len()), (9, 9, 0));
    assert!(w.is_empty());
    assert!(Workspace::new(4, 4).is_empty());
}
