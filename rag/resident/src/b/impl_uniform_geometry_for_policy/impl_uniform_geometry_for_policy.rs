use crate::a::load_policy::LoadPolicy;
use crate::a::uniform_geometry::UniformGeometry;
use std::cmp::Ord;

impl UniformGeometry {
    pub(crate) fn for_policy(entry_bytes: u64, policy: &LoadPolicy) -> Self {
        let capacity = if entry_bytes == 0 {
            1
        } else {
            (policy.segment_bytes() / entry_bytes).max(1)
        };
        Self::new(entry_bytes, capacity)
    }
}
