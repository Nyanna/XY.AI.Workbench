use crate::a::extensions::Extensions;

impl Extensions {
    pub(crate) fn len(&self) -> usize {
        self.map.len()
    }
}
