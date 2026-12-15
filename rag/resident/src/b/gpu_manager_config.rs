use crate::a::d_type_d::DTypeD;
use crate::a::slot_class::SlotClass;
use std::clone::Clone;

#[derive(Clone, Debug)]
pub(crate) struct GpuManagerConfig {
    /// Token limit of every slot; `SlotClass::custom(1)` for one vector per entry.
    pub(crate) class: SlotClass,
    pub(crate) dim: u32,
    /// F32, F16 or BF16; must equal `Index::dtype()`.
    pub(crate) dtype: DTypeD,
    /// Requested length of a new segment, at least one slot.
    pub(crate) segment_bytes: u64,
}
