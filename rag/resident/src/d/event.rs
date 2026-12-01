use crate::c::inner_device::InnerDevice;
use std::clone::Clone;
use std::sync::Arc;

/// Opaque completion marker. Clones share the same underlying marker.
#[derive(Clone)]
pub(crate) struct Event {
    pub(crate) inner: Arc<InnerDevice>,
}
