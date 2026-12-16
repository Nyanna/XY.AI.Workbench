use crate::d::cpu_kernel_register::CpuKernelRegister;
use crate::a::d_type_d::DTypeD;
use crate::d::kernel_enum::Kernel;
use crate::a::kernel_error::KernelError;
use crate::e::kernel_provider::KernelProvider;
use crate::a::variant::Variant;
use std::mem::drop;
use std::ops::Add;
use std::option::Option::None;
use std::string::ToString;
use std::time::Duration;
use std::time::Instant;

#[test]
fn provider_kernels_count_as_in_use_until_dropped() {
    let register = CpuKernelRegister::with_builtin();
    let variant = Variant { dim: None, tile: None };
    let held = KernelProvider::request(&register, "score_dot", DTypeD::F32, variant)
        .unwrap();
    let far = Instant::now() + Duration::from_secs(3600);
    assert!(register.evict_expired(far, Duration::from_secs(1)).is_empty());
    drop(held);
    assert_eq!(
        register.evict_expired(far, Duration::from_secs(1)), vec!["kernel:score_dot:F32"
        .to_string()]
    );
}
