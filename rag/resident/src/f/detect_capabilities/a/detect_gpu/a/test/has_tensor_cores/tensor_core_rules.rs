use crate::a::compute_capability::ComputeCapability;
use crate::f::detect_capabilities::a::detect_gpu::a::has_tensor_cores::has_tensor_cores;
use std::option::Option::None;
use std::option::Option::Some;

#[test]
fn tensor_core_rules() {
    let cc75 = ComputeCapability::new(7, 5);
    assert!(! has_tensor_cores(cc75, Some("NVIDIA GeForce GTX 1660 SUPER")));
    assert!(! has_tensor_cores(cc75, Some("nvidia geforce gtx 1650")));
    assert!(! has_tensor_cores(cc75, Some("GTX16xx")));
    assert!(! has_tensor_cores(cc75, Some("chip tu116-300")));
    assert!(! has_tensor_cores(cc75, Some("Tu117")));
    assert!(has_tensor_cores(cc75, Some("NVIDIA GeForce RTX 2060")));
    assert!(has_tensor_cores(cc75, None));
    assert!(has_tensor_cores(ComputeCapability::new(8, 6), Some("RTX 3090")));
    assert!(! has_tensor_cores(ComputeCapability::new(6, 1), None));
    assert!(! has_tensor_cores(ComputeCapability::new(6, 1), Some("Tesla P100")));
}
