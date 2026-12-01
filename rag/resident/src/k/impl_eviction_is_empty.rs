use crate::i::eviction::Eviction;

impl Eviction {
    pub(crate) fn is_empty(&self) -> bool {
        self.len() == 0
    }
}
