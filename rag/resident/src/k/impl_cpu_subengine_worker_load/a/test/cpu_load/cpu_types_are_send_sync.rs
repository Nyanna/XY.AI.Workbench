use crate::c::cpu_error::CpuError;
use crate::k::impl_cpu_subengine_worker_load::a::cpu_load::CpuLoad;
use crate::i::cpu_manager::CpuManager;
use crate::j::cpu_subengine::CpuSubengine;
use std::marker::Send;
use std::marker::Sync;

#[test]
fn cpu_types_are_send_sync() {
    fn check<T: Send + Sync>() {}
    check::<CpuSubengine>();
    check::<CpuManager>();
    check::<CpuLoad>();
    check::<CpuError>();
}
