use crate::a::pareto_front::pareto_front;

#[test]
fn front_duplicates_keep_first() {
    let items = vec![("a", 1.0, 0.5), ("b", 1.0, 0.5)];
    let f = pareto_front(&items, |x| (x.1, x.2));
    assert_eq!(f, vec![("a", 1.0, 0.5)]);
}
