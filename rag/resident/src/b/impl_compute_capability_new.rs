use crate::a::compute_capability::ComputeCapability;

impl ComputeCapability {
    pub(crate) const fn new(major: u32, minor: u32) -> Self {
        Self { major, minor }
    }
}

#[cfg(test)]
#[path = "test/impl_compute_capability_new.rs"]
mod tests;
