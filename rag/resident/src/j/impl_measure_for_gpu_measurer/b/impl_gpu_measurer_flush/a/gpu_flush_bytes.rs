pub(crate) const GPU_FLUSH_BYTES: u64 = 64 * 1024 * 1024;

#[cfg(test)]
#[path = "test/gpu_flush_bytes.rs"]
mod tests;
