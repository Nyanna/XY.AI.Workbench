use crate::c::capability_set::CapabilitySet;
use crate::a::cpu_features::CpuFeatures;
use crate::a::name::Name;
use crate::c::fp16_storage_fp32_compute::fp16_storage_fp32_compute;
use crate::c::fp32_fn::fp32;
use crate::c::int8::int8;
use crate::c::int8_vnni::int8_vnni;
use crate::c::operands::operands;
use crate::c::scoring_fn::scoring;
use crate::c::thread_count::thread_count;
use crate::f::detect_capabilities::a::cpu_capabilities::a::thread_counts::thread_counts;
use std::convert::From;

pub(crate) fn cpu_capabilities(f: CpuFeatures, logical_cores: usize) -> CapabilitySet {
    let mut caps = CapabilitySet::new();
    caps.add(operands(), fp32());
    if f.f16c {
        caps.add(operands(), fp16_storage_fp32_compute());
    }
    caps.add(scoring(), fp32());
    if f.avx2 || f.vnni {
        caps.add(scoring(), int8());
    }
    if f.vnni {
        caps.add(scoring(), int8_vnni());
    }
    for n in thread_counts(logical_cores) {
        caps.add(thread_count(), Name::from_number(u64::from(n)));
    }
    caps
}
