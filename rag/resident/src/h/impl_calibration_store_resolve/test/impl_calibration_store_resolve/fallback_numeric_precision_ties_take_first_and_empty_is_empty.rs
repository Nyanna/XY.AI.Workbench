use crate::c::capability_set::CapabilitySet;
use crate::c::combination::Combination;
use crate::a::name::Name;
#[cfg(test)]
use crate::h::impl_calibration_store_resolve::impl_calibration_store_resolve::tests::comb::comb;
use crate::h::impl_calibration_store_resolve::b::most_precise_combination::most_precise_combination;
use crate::c::scoring_fn::scoring;

#[test]
fn fallback_numeric_precision_ties_take_first_and_empty_is_empty() {
    let c = CapabilitySet::new().with(crate::c::scoring_fn::scoring(), "2").with(crate::c::scoring_fn::scoring(), "1");
    assert_eq!(most_precise_combination(& c), comb(& [("scoring", "1")]));
    assert_eq!(most_precise_combination(& CapabilitySet::new()), comb(& []));
}
