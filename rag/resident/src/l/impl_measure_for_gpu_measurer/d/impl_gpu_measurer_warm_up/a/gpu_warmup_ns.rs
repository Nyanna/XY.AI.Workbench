pub(crate) const GPU_WARMUP_NS: u64 = 100_000_000;

#[cfg(test)]
#[path = "test/gpu_warmup_ns.rs"]
mod tests;
