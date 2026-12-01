use crate::a::workspace::Workspace;

#[test]
fn workspace_split_front_basic() {
    let (f, r) = Workspace::new(10, 25).split_front(4);
    assert_eq!(f, Workspace::new(10, 14));
    assert_eq!(r, Workspace::new(14, 25));
}
