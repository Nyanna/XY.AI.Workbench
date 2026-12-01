use crate::a::backing::Backing;
use std::ops::Deref;

impl Backing {
    pub(crate) fn bytes(&self) -> &[u8] {
        match self {
            Backing::Mapped(map) => map.deref(),
            Backing::Heap(data) => data.as_slice(),
        }
    }
}
