#[cfg(target_arch = "x86_64")]
pub(crate) mod sq_dist_cpu_compute;
#[cfg(target_arch = "aarch64")]
pub(crate) mod sq_dist_cpu_compute_a;
