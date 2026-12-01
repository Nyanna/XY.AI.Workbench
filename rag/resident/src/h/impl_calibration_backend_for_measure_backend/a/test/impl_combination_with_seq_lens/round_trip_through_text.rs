use crate::c::combination::Combination;
use crate::c::combination_error::CombinationError;
use std::clone::Clone;

#[test]
fn round_trip_through_text() {
    let c = Combination::new()
        .with("x y", "1 2")
        .unwrap()
        .with("scoring", "fp32")
        .unwrap();
    assert_eq!(c.to_text().parse::<Combination>().unwrap(), c);
    assert_eq!("".parse::<Combination>().unwrap(), Combination::new());
    let with_lens = c.clone().with_seq_lens(vec![3, 4]);
    assert_eq!(with_lens.to_text(), c.to_text());
    assert!(with_lens.to_text().parse::<Combination>().unwrap().seq_lens.is_empty());
}
