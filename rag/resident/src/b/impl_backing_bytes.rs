use crate::a::backing::Backing;
use std::ops::Deref;
use crate::a::backing::Backing::Heap;
use crate::a::backing::Backing::Mapped;

impl Backing {
    pub(crate) fn bytes(&self) -> &[u8] {
        match self {
            Mapped(map) => map.deref(),
            Heap(data) => data.as_slice(),
        }
    }
}
