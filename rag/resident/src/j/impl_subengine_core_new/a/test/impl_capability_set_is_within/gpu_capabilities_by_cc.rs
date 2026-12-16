use crate::c::capability_set::CapabilitySet;
use crate::a::compute_capability::ComputeCapability;
use crate::a::name::Name;
use crate::c::accumulator::accumulator;
use crate::c::fp16::fp16;
use crate::c::fp32_fn::fp32;
use crate::c::fusion::fusion;
use crate::f::detect_capabilities::a::detect_gpu::a::gpu_capabilities::gpu_capabilities;
use crate::j::impl_subengine_core_new::a::gpu_reference::gpu_reference;
use crate::j::impl_subengine_core_new::a::impl_capability_set_is_within::tests::has::has;
use crate::c::int8_dp4a::int8_dp4a;
use crate::c::off_capability::offCapability;
use crate::c::on_::on;
use crate::c::operands::operands;
use crate::c::scoring_fn::scoring;
use crate::c::thread_count::thread_count;

#[test]
fn gpu_capabilities_by_cc() {
    let old = gpu_capabilities(ComputeCapability::new(5, 2));
    assert!(! has(& old, crate::c::operands::operands(), crate::c::fp16::fp16()));
    assert!(! has(& old, crate::c::scoring_fn::scoring(), crate::c::int8_dp4a::int8_dp4a()));
    assert!(has(& old, crate::c::scoring_fn::scoring(), crate::c::fp32_fn::fp32()));
    let fp16_only = gpu_capabilities(ComputeCapability::new(5, 3));
    assert!(has(& fp16_only, crate::c::operands::operands(), crate::c::fp16::fp16()));
    assert!(has(& fp16_only, crate::c::accumulator::accumulator(), crate::c::fp16::fp16()));
    assert!(has(& fp16_only, crate::c::scoring_fn::scoring(), crate::c::fp16::fp16()));
    assert!(! has(& fp16_only, crate::c::scoring_fn::scoring(), crate::c::int8_dp4a::int8_dp4a()));
    let dp4a = gpu_capabilities(ComputeCapability::new(6, 1));
    assert!(has(& dp4a, crate::c::scoring_fn::scoring(), crate::c::int8_dp4a::int8_dp4a()));
    for cc in [(5, 2), (5, 3), (6, 1), (7, 5), (12, 0)] {
        let caps = gpu_capabilities(ComputeCapability::new(cc.0, cc.1));
        assert!(caps.is_within(& gpu_reference()));
        assert!(has(& caps, crate::c::fusion::fusion(), crate::c::on_::on()));
        assert!(has(& caps, crate::c::fusion::fusion(), crate::c::off_capability::offCapability()));
        assert!(caps.values(& crate::c::thread_count::thread_count()).is_none());
    }
}
