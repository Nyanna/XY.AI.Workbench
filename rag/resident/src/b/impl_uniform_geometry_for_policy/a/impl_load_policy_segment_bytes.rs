use crate::a::load_policy::LoadPolicy;

impl LoadPolicy {
    pub(crate) fn segment_bytes(&self) -> u64 {
        self.segment_bytes
    }
}
