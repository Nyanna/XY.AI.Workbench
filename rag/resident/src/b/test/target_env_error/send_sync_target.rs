use crate::a::compute_capability::ComputeCapability;
use crate::b::target_env_error::TargetEnvError;
use std::marker::Send;
use std::marker::Sync;

#[test]
fn send_syncTarget() {
    fn check<T: Send + Sync + 'static>() {}
    check::<ComputeCapability>();
    check::<TargetEnvError>();
}
