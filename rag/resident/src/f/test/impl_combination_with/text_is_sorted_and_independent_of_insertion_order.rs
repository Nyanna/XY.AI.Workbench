use crate::c::combination::Combination;
use crate::c::combination_error::CombinationError;
#[cfg(test)]
use crate::f::impl_combination_with::tests::hash_of_combination::hash_ofCombination;
use std::string::ToString;

#[test]
fn text_is_sorted_and_independent_of_insertion_order() {
    let a = Combination::new()
        .with("scoring", "fp16")
        .unwrap()
        .with("batch_size", 4u64)
        .unwrap();
    let b = Combination::new()
        .with("batch_size", "4")
        .unwrap()
        .with("scoring", "fp16")
        .unwrap();
    assert_eq!(a.to_text(), "batch_size=4, scoring=fp16");
    assert_eq!(a, b);
    assert_eq!(hash_ofCombination(&a), hash_ofCombination(&b));
    assert_eq!(a.to_string(), a.to_text());
    assert_eq!(Combination::new().to_text(), "");
}
