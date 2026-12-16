use crate::a::backing::Backing;
use crate::a::backing::Backing::Heap;
use crate::a::backing::Backing::Mapped;
use std::ops::Deref;

impl Backing {
    pub(crate) fn bytes(&self) -> &[u8] {
        match self {
            Mapped(map) => map.deref(),
            Heap(data) => data.as_slice(),
        }
    }
}
