use crate::b::cpu_kernel_key::CpuKernelKey;
use crate::d::cpu_kernel_register::CpuKernelRegister;
use crate::a::d_type_d::DTypeD;
use crate::c::kernel_state::KernelState;
use crate::b::live_kernel::LiveKernel;
use crate::k::impl_cpu_subengine_evict_expired::a::impl_cpu_kernel_register_evict_expired::a::kernel_resource_key::kernel_resource_key;
use crate::a::lock::lock;
use std::clone::Clone;
use std::cmp::PartialOrd;
use std::iter::IntoIterator;
use std::iter::Iterator;
use std::string::String;
use std::sync::Arc;
use std::time::Duration;
use std::time::Instant;
use std::vec::Vec;

impl CpuKernelRegister {
    /// Drops unused live kernels idle for at least `ttl`. Returns the `kernel_resource_key` of each dropped kernel.
    pub(crate) fn evict_expired(&self, now: Instant, ttl: Duration) -> Vec<String> {
        let mut st = lock(&self.state);
        let expired: Vec<CpuKernelKey> = st
            .live
            .iter()
            .filter(|(_, live)| {
                Arc::strong_count(&live.handle) == 1
                    && now.saturating_duration_since(live.last_used) >= ttl
            })
            .map(|(key, _)| key.clone())
            .collect();
        for key in &expired {
            st.live.remove(key);
        }
        let mut keys: Vec<String> = expired
            .into_iter()
            .map(|(name, dtype)| kernel_resource_key(&name, dtype))
            .collect();
        keys.sort();
        keys
    }
}
