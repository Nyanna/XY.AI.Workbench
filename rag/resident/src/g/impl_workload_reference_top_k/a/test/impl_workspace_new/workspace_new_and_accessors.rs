use crate::a::workspace::Workspace;

#[test]
fn workspace_new_and_accessors() {
    let w = Workspace::new(2, 10);
    assert_eq!((w.start(), w.end(), w.len()), (2, 10, 8));
    assert_eq!(w.range(), 2..10);
    assert!(!w.is_empty());
}
