use crate::c::capability_set::CapabilitySet;
use crate::a::name::Name;
use crate::c::fp16_storage_fp32_compute::fp16_storage_fp32_compute;
use crate::c::fp32_fn::fp32;
use crate::c::int8::int8;
use crate::c::int8_vnni::int8_vnni;
use crate::c::operands::operands;
use crate::c::scoring_fn::scoring;

/// Upper bound of what any CPU backend may support.
pub(crate) fn cpu_reference() -> CapabilitySet {
    
    
    let mut s = CapabilitySet::new();
    for v in [fp32(), fp16_storage_fp32_compute()] {
        s.add(operands(), v);
    }
    for v in [fp32(), int8(), int8_vnni()] {
        s.add(scoring(), v);
    }
    s
}
