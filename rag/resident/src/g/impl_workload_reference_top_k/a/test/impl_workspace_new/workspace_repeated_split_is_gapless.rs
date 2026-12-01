use crate::a::workspace::Workspace;

#[test]
fn workspace_repeated_split_is_gapless() {
    let mut rest = Workspace::new(5, 105);
    let mut cursor = 5;
    let mut launches = 0;
    while !rest.is_empty() {
        let (f, r) = rest.split_front(32);
        assert!(f.len() <= 32 && !f.is_empty());
        assert_eq!(f.start(), cursor);
        assert_eq!(r.start(), f.end());
        assert_eq!(f.len() + r.len(), rest.len());
        cursor = f.end();
        rest = r;
        launches += 1;
    }
    assert_eq!(cursor, 105);
    assert_eq!(launches, 4);
}
