use crate::a::workspace::Workspace;

#[test]
fn workspace_split_front_edges() {
    let w = Workspace::new(3, 8);
    let (f, r) = w.split_front(0);
    assert_eq!((f, r), (Workspace::new(3, 3), w));
    let (f, r) = w.split_front(5);
    assert_eq!((f, r), (w, Workspace::new(8, 8)));
    let (f, r) = w.split_front(u32::MAX);
    assert_eq!((f, r), (w, Workspace::new(8, 8)));
    let (f, r) = Workspace::new(6, 6).split_front(3);
    assert!(f.is_empty() && r.is_empty());
}
