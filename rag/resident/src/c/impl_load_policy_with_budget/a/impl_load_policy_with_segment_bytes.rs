use crate::a::load_policy::LoadPolicy;

impl LoadPolicy {
    pub(crate) fn with_segment_bytes(mut self, b: u64) -> Self {
        self.segment_bytes = b;
        self
    }
}

#[cfg(test)]
#[path = "test/impl_load_policy_with_segment_bytes.rs"]
mod tests;
