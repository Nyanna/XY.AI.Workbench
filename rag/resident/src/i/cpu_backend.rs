use crate::h::inner_cpu::InnerCpu;
use std::sync::Arc;

/// Thread-safe; `Send + Sync`.
pub(crate) struct CpuBackend {
    pub(crate) inner: Arc<InnerCpu>,
}

#[cfg(test)]
#[path = "test/cpu_backend.rs"]
mod tests;
