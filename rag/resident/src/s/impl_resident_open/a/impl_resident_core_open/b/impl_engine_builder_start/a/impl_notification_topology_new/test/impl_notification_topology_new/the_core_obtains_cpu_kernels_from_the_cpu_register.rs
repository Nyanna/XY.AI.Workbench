use crate::b::compute_path::ComputePath;
use crate::a::cpu_score_kernel::CpuScoreKernel;
use crate::j::cpu_subengine::CpuSubengine;
use crate::a::d_type_d::DTypeD;
use crate::d::kernel_enum::Kernel;
use crate::a::kernel_error::KernelError;
use crate::i::subengine_core::SubengineCore;
use crate::b::subengine_error::SubengineError;
use crate::a::variant::Variant;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::sub::sub;
use crate::d::kernel_enum::Kernel::Cpu;
use crate::a::lane_kind::LaneKind::Query;
use std::mem::drop;
use std::ops::Add;
use std::option::Option::None;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::string::ToString;
use std::time::Duration;
use std::time::Instant;

#[test]
fn the_core_obtains_cpu_kernels_from_the_cpu_register() {
    let sub = sub();
    let path = ComputePath {
        kernel: "score_dot".to_string(),
        dtype: DTypeD::F32,
        variant: Variant { dim: None, tile: None },
        lane: Query,
    };
    let Ok(Cpu(kernel)) = sub.core().kernel(&path) else {
        panic!("expected a cpu kernel");
    };
    let mut out = [0.0];
    kernel.score(&[1.0, 2.0], &[3.0, 4.0], 2, &mut out);
    assert_eq!(out[0], 11.0);
    let far = Instant::now() + Duration::from_secs(3600);
    assert!(sub.evict_expired(far).is_empty());
    drop(kernel);
    assert_eq!(sub.evict_expired(far), vec!["kernel:score_dot:F32".to_string()]);
    let missing = ComputePath {
        kernel: "nope".to_string(),
        ..path
    };
    assert!(
        matches!(sub.core().kernel(& missing),
        Err(SubengineError::Kernel(KernelError::UnknownKernel(_))))
    );
}
