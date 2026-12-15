use crate::a::gpu_event_backend::GpuEventBackend;
use std::any::Any;
use std::boxed::Box;
use std::fmt;
use std::marker::Send;
use std::marker::Sync;
use std::mem::drop;
use std::ops::FnOnce;
use std::option::Option::None;
use std::option::Option;
use std::result::Result::Ok;
use std::result::Result;
use std::string::String;
use std::fmt::Debug;

/// Opaque stream. Implemented by the GPU binding; CPU lanes have none.
pub(crate) trait StreamBackend: Send + Sync + Debug {
    fn record_event(&self) -> Result<Box<dyn GpuEventBackend>, String>;
    /// Runs `f` once all work enqueued on the stream so far has completed, on a thread owned by
    /// the backend. `f` must not call into the device API. `Ok(true)`: registered.
    /// `Ok(false)`: not supported, `f` is dropped unused.
    fn notify_on_complete(&self, f: Box<dyn FnOnce() + Send>) -> Result<bool, String> {
        drop(f);
        Ok(false)
    }
    /// Lets the binding that created the stream recover its concrete type; `None` by default.
    fn as_any(&self) -> Option<&dyn Any> {
        None
    }
}
