use crate::c::capability_set::CapabilitySet;
use crate::a::cpu_features::CpuFeatures;
use crate::a::name::Name;
use crate::f::detect_capabilities::a::cpu_capabilities::cpu_capabilities::cpu_capabilities;
use crate::c::fp16_storage_fp32_compute::fp16_storage_fp32_compute;
#[cfg(test)]
use crate::j::impl_subengine_core_new::a::impl_capability_set_is_within::tests::has::has;
use crate::c::int8::int8;
use crate::c::int8_vnni::int8_vnni;
use crate::c::operands::operands;
use crate::c::scoring_fn::scoring;
use std::default::Default;

#[test]
fn cpu_feature_dependent_values() {
    let f16c = cpu_capabilities(
        CpuFeatures {
            f16c: true,
            ..Default::default()
        },
        4,
    );
    assert!(has(& f16c, crate::c::operands::operands(), crate::c::fp16_storage_fp32_compute::fp16_storage_fp32_compute()));
    assert!(! has(& f16c, crate::c::scoring_fn::scoring(), crate::c::int8::int8()));
    let avx2 = cpu_capabilities(
        CpuFeatures {
            avx2: true,
            ..Default::default()
        },
        4,
    );
    assert!(has(& avx2, crate::c::scoring_fn::scoring(), crate::c::int8::int8()));
    assert!(! has(& avx2, crate::c::scoring_fn::scoring(), crate::c::int8_vnni::int8_vnni()));
    assert!(! has(& avx2, crate::c::operands::operands(), crate::c::fp16_storage_fp32_compute::fp16_storage_fp32_compute()));
    let vnni = cpu_capabilities(
        CpuFeatures {
            vnni: true,
            ..Default::default()
        },
        4,
    );
    assert!(has(& vnni, crate::c::scoring_fn::scoring(), crate::c::int8::int8()));
    assert!(has(& vnni, crate::c::scoring_fn::scoring(), crate::c::int8_vnni::int8_vnni()));
    let fma = cpu_capabilities(
        CpuFeatures {
            fma: true,
            ..Default::default()
        },
        4,
    );
    assert_eq!(fma, cpu_capabilities(CpuFeatures::default(), 4));
}
