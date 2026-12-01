use crate::e::after_write_fn::AfterWriteFn;
use crate::d::resolve_fn::ResolveFn;
use std::boxed::Box;

/// Sink on top of `memory_access`: resolve, write, `after_write`, `Event::wait`.
pub(crate) struct AccessSink {
    pub(crate) resolve: Box<ResolveFn>,
    pub(crate) after_write: Box<AfterWriteFn>,
}
