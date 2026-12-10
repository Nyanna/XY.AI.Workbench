#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::cpu_handle_factory::b::impl_cpu_subengine_new::a::impl_cpu_kernel_register_with_builtin::impl_cpu_kernel_register_with_builtin::tests::const_kernel::ConstKernel;
use crate::d::cpu_kernel_register::CpuKernelRegister;
use crate::a::cpu_score_kernel::CpuScoreKernel;
use crate::a::d_type::DType;
use crate::a::kernel_error::KernelError;
use std::mem::drop;
use std::ops::Add;
use std::ops::Mul;
use std::ops::Sub;
use std::result::Result::Err;
use std::string::ToString;
use std::sync::Arc;
use std::time::Duration;
use std::time::Instant;

#[test]
fn register_registers_requests_and_evicts() {
    let register = CpuKernelRegister::with_builtin();
    let now = Instant::now();
    assert!(
        matches!(register.register("score_dot", DType::F32, Arc::new(ConstKernel(0.0))),
        Err(KernelError::Unavailable(_)))
    );
    register.register("score_dot", DType::F16, Arc::new(ConstKernel(1.0))).unwrap();
    assert!(
        matches!(register.request_at("missing", DType::F32, now),
        Err(KernelError::UnknownKernel(ref n)) if n.contains("missing"))
    );
    let ttl = Duration::from_secs(30);
    let held = register.request_at("score_dot", DType::F32, now).unwrap();
    let released = register.request_at("score_negl2", DType::F32, now).unwrap();
    drop(released);
    assert!(
        register.evict_expired(now + ttl - Duration::from_millis(1), ttl).is_empty()
    );
    assert_eq!(
        register.evict_expired(now + ttl, ttl), vec!["kernel:score_negl2:F32"
        .to_string()]
    );
    assert!(register.evict_expired(now + ttl * 10, ttl).is_empty());
    let again = register.request_at("score_dot", DType::F32, now + ttl).unwrap();
    assert!(Arc::ptr_eq(& held, & again));
    drop((held, again));
    let later = now + ttl * 3;
    assert_eq!(
        register.evict_expired(later, ttl), vec!["kernel:score_dot:F32".to_string()]
    );
    let recreated = register.request_at("score_dot", DType::F32, later).unwrap();
    let mut out = [0.0];
    recreated.score(&[1.0, 2.0], &[3.0, 4.0], 2, &mut out);
    assert_eq!(out[0], 11.0);
    let custom = register.request_at("score_dot", DType::F16, later).unwrap();
    custom.score(&[], &[], 0, &mut out);
    assert_eq!(out[0], 1.0);
}
