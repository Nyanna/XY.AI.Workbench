use crate::c::capability_set::CapabilitySet;
use crate::c::combination::Combination;
use crate::a::name::Name;
use crate::c::accumulator::accumulator;
use crate::c::batch_size_capability::batch_sizeCapability;
use crate::c::fp16::fp16;
use crate::c::fp16_storage_fp32_compute::fp16_storage_fp32_compute;
use crate::c::fp32_fn::fp32;
use crate::c::fusion::fusion;
use crate::c::int8::int8;
use crate::c::int8_vnni::int8_vnni;
use crate::i::impl_calibration_store_resolve::a::most_precise_combination::most_precise_combination;
use crate::c::operands::operands;
use crate::c::scoring_fn::scoring;
use std::clone::Clone;
use std::ops::Index;

#[test]
fn fallback_prefers_precision_and_first_value() {
    let c = CapabilitySet::new()
        .with(operands(), int8())
        .with(operands(), fp16())
        .with(operands(), fp32())
        .with(accumulator(), fp16())
        .with(accumulator(), fp16_storage_fp32_compute())
        .with(scoring(), int8_vnni())
        .with(scoring(), int8())
        .with(scoring(), "zzz")
        .with(batch_sizeCapability(), "16")
        .with(batch_sizeCapability(), "4")
        .with(batch_sizeCapability(), "8")
        .with(fusion(), "b")
        .with(fusion(), "a")
        .with(fusion(), "10");
    let m = most_precise_combination(&c).values().clone();
    assert_eq!(m[& crate::c::operands::operands()], crate::c::fp32_fn::fp32());
    assert_eq!(m[& crate::c::accumulator::accumulator()], crate::c::fp16_storage_fp32_compute::fp16_storage_fp32_compute());
    assert_eq!(m[& crate::c::scoring_fn::scoring()], crate::c::int8::int8());
    assert_eq!(m[& crate::c::batch_size_capability::batch_sizeCapability()].as_str(), "4");
    assert_eq!(m[& crate::c::fusion::fusion()].as_str(), "10");
    assert_eq!(m.len(), 5);
    for (axis, value) in &m {
        assert!(c.contains(axis, value));
    }
}
