use crate::b::pareto_front_pairs::pareto_front_pairs;

#[test]
fn front_basic_and_non_finite() {
    let f = pareto_front_pairs(&[
        (3.0, 0.1),
        (1.0, 0.9),
        (2.0, 0.95),
        (2.0, 0.5),
        (4.0, 0.1),
        (f64::NAN, 0.0),
        (1.0, f64::INFINITY),
    ]);
    assert_eq!(f, vec![(1.0, 0.9), (2.0, 0.5), (3.0, 0.1)]);
    assert!(pareto_front_pairs(&[]).is_empty());
    assert!(pareto_front_pairs(&[(f64::NAN, 1.0)]).is_empty());
}
