use crate::a::d_type_d::DTypeD;
use crate::a::device_handle::DeviceHandle;
use crate::b::tile_ops::TileOps;
use std::sync::Arc;

pub(crate) struct TiledMaxSim {
    pub(crate) device: DeviceHandle,
    pub(crate) precision: DTypeD,
    pub(crate) tile_size: usize,
    pub(crate) ops: Arc<dyn TileOps>,
}
