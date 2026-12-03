use crate::a::d_type::DType;
use crate::a::precision::Precision;
use crate::a::profile_selector::ProfileSelector;
use crate::b::axis_capability::AxisCapability;
use crate::b::value_capability::ValueCapability;
use crate::c::fp16::fp16;
use crate::c::fp32::fp32;
use crate::c::operands::operands;
use crate::c::precision_profile::PrecisionProfile;
use crate::t::scoring_dtype::scoring_dtype;
use std::collections::BTreeMap;
use std::sync::atomic::Ordering;

fn profile(position: u8, operands_value: ValueCapability) -> PrecisionProfile {
    let config: BTreeMap<AxisCapability, ValueCapability> =
        BTreeMap::from([(operands(), operands_value)]);
    PrecisionProfile { position: Precision::new(position), config }
}

#[test]
fn only_profiles_of_the_storage_dtype_take_part() {
    let selector = ProfileSelector::default();
    let profiles = [profile(0, fp16()), profile(255, fp32())];
    assert_eq!(scoring_dtype(&selector, &profiles, Precision::new(255), DType::F16), DType::F16);
    assert_eq!(scoring_dtype(&selector, &profiles, Precision::new(0), DType::F32), DType::F32);
    assert!(!selector.locked.load(Ordering::SeqCst));
}

#[test]
fn without_a_fitting_profile_the_storage_dtype_applies_and_the_selector_stays_open() {
    let selector = ProfileSelector::default();
    assert_eq!(scoring_dtype(&selector, &[], Precision::new(10), DType::F16), DType::F16);
    let profiles = [profile(255, fp32())];
    assert_eq!(scoring_dtype(&selector, &profiles, Precision::new(10), DType::F16), DType::F16);
    assert!(!selector.locked.load(Ordering::SeqCst), "an empty choice must not lock the model");
}

#[test]
fn a_locked_selector_falls_back_to_the_storage_dtype() {
    let selector = ProfileSelector::default();
    selector.locked.store(true, Ordering::SeqCst);
    let profiles = [profile(255, fp16())];
    assert_eq!(scoring_dtype(&selector, &profiles, Precision::new(255), DType::F16), DType::F16);
}
