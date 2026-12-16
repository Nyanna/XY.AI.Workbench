use crate::c::capability_set::CapabilitySet;
use crate::a::device_kind::DeviceKind;
use crate::a::name::Name;
use crate::c::accumulator::accumulator;
use crate::c::fp16::fp16;
use crate::c::fp16_storage_fp32_compute::fp16_storage_fp32_compute;
use crate::c::fp32_fn::fp32;
use crate::c::fusion::fusion;
use crate::c::int8::int8;
use crate::c::int8_dp4a::int8_dp4a;
use crate::c::int8_vnni::int8_vnni;
use crate::c::off_capability::offCapability;
use crate::c::on_::on;
use crate::c::operands::operands;
use crate::e::precision_capabilities::precision_capabilities::precision_capabilities;
use crate::c::scoring_fn::scoring;

pub(crate) fn builtin_catalog(kind: DeviceKind) -> CapabilitySet {
    let mut catalog = precision_capabilities(kind);
    match kind {
        DeviceKind::Cpu => {
            catalog.add(crate::c::operands::operands(), crate::c::fp16_storage_fp32_compute::fp16_storage_fp32_compute());
            catalog.add(crate::c::scoring_fn::scoring(), crate::c::int8::int8());
            catalog.add(crate::c::scoring_fn::scoring(), crate::c::int8_vnni::int8_vnni());
        }
        DeviceKind::Gpu => {
            catalog.add(crate::c::scoring_fn::scoring(), crate::c::int8_dp4a::int8_dp4a());
            catalog.add(crate::c::accumulator::accumulator(), crate::c::fp32_fn::fp32());
            catalog.add(crate::c::accumulator::accumulator(), crate::c::fp16::fp16());
            catalog.add(crate::c::fusion::fusion(), crate::c::on_::on());
            catalog.add(crate::c::fusion::fusion(), crate::c::off_capability::offCapability());
        }
        #[allow(unreachable_patterns)]
        _ => {}
    }
    catalog
}
