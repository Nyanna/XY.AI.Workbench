use crate::c::access_region::AccessRegion;
use crate::f::access_sink::AccessSink;
use crate::e::after_write_fn::AfterWriteFn;
use crate::d::event::Event;
use crate::b::region_handle::RegionHandle;
use crate::d::resolve_fn::ResolveFn;
use std::boxed::Box;

impl AccessSink {
    /// `after_write` runs after the write. Mapped memory: perform the flush and
    /// return `Ok(None)`. Copy stream: return `Ok(Some(event))` of the copy.
    pub(crate) fn new(resolve: Box<ResolveFn>, after_write: Box<AfterWriteFn>) -> AccessSink {
        AccessSink { resolve, after_write }
    }
}
