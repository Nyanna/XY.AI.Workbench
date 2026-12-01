use crate::c::cpu_error::CpuError;
use crate::i::cpu_manager::CpuManager;
use crate::j::cpu_subengine::CpuSubengine;
use crate::a::cpu_topology::CpuTopology;
use std::marker::Send;
use std::marker::Sync;

#[test]
fn cpu_types_are_send_sync() {
    fn check<T: Send + Sync>() {}
    check::<CpuSubengine>();
    check::<CpuManager>();
    check::<CpuTopology>();
    check::<CpuError>();
}
