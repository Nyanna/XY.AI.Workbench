use crate::c::capability_set::CapabilitySet;
use crate::c::combination::Combination;
use crate::c::combination_error::CombinationError;
use crate::a::name::Name;
use crate::c::batch_size_capability::batch_sizeCapability;
use crate::c::fp16::fp16;
use crate::c::fp32_fn::fp32;
use crate::c::scoring_fn::scoring;
use std::clone::Clone;
use std::option::Option::Some;
use std::result::Result::Err;

#[test]
fn capability_conversion() {
    let set = CapabilitySet::new()
        .with(crate::c::scoring_fn::scoring(), crate::c::fp16::fp16())
        .with(crate::c::batch_size_capability::batch_sizeCapability(), "4");
    let c = Combination::from_capability(&set).unwrap();
    assert_eq!(c.value(&crate::c::scoring_fn::scoring()), Some(&crate::c::fp16::fp16()));
    assert!(c.seq_lens.is_empty());
    assert_eq!(c.to_capability(), set);

    let multi = set.clone().with(crate::c::scoring_fn::scoring(), crate::c::fp32_fn::fp32());
    assert_eq!(
        Combination::from_capability(&multi),
        Err(CombinationError::NotSingleValued { axis: crate::c::scoring_fn::scoring(), count: 2 })
    );
    assert_eq!(
        Combination::from_capability(&CapabilitySet::new()).unwrap(),
        Combination::new()
    );
}
