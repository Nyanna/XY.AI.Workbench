use crate::a::workspace::Workspace;

#[test]
fn workspace_split_front_no_overflow_at_u32_max() {
    let w = Workspace::new(u32::MAX - 2, u32::MAX);
    let (f, r) = w.split_front(u32::MAX);
    assert_eq!(f, w);
    assert!(r.is_empty());
    let w = Workspace::new(0, u32::MAX);
    let (f, r) = w.split_front(u32::MAX - 1);
    assert_eq!(f.len(), u32::MAX - 1);
    assert_eq!(r.len(), 1);
}
