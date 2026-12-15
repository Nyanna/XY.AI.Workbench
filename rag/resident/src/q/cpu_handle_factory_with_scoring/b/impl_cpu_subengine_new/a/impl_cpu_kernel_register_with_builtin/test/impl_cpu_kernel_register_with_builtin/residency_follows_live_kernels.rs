use crate::d::cpu_kernel_register::CpuKernelRegister;
use crate::a::d_type_d::DTypeD;
use crate::a::kernel_error::KernelError;
use crate::e::kernel_provider::KernelProvider;
use std::mem::drop;
use std::ops::Add;
use std::time::Duration;
use std::time::Instant;

#[test]
fn residency_follows_live_kernels() {
    let register = CpuKernelRegister::with_builtin();
    let now = Instant::now();
    assert!(! register.is_resident("score_dot", DTypeD::F32));
    let kernel = register.request_at("score_dot", DTypeD::F32, now).unwrap();
    assert!(register.is_resident("score_dot", DTypeD::F32));
    assert!(! register.is_resident("score_dot", DTypeD::F16));
    drop(kernel);
    let ttl = Duration::from_secs(30);
    register.evict_expired(now + ttl, ttl);
    assert!(! register.is_resident("score_dot", DTypeD::F32));
}
