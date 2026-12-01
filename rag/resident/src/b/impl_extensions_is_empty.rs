use crate::a::extensions::Extensions;

impl Extensions {
    pub(crate) fn is_empty(&self) -> bool {
        self.map.is_empty()
    }
}
