use crate::a::load_policy::LoadPolicy;

impl LoadPolicy {
    pub(crate) fn direct_map_max_bytes(&self) -> u64 {
        self.direct_map_max_bytes
    }
}

#[cfg(test)]
#[path = "test/impl_load_policy_direct_map_max_bytes.rs"]
mod tests;
