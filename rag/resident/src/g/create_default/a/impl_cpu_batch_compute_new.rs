use crate::a::cpu_batch_compute::CpuBatchCompute;

impl CpuBatchCompute {
    pub(crate) fn new() -> Self {
        CpuBatchCompute
    }
}

#[cfg(test)]
#[path = "test/impl_cpu_batch_compute_new.rs"]
mod tests;
