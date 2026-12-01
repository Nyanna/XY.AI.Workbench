use crate::a::load_policy::LoadPolicy;

impl LoadPolicy {
    pub(crate) fn with_direct_map_max_bytes(mut self, b: u64) -> Self {
        self.direct_map_max_bytes = b;
        self
    }
}
