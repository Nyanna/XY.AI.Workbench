use crate::o::engine::Engine;
use crate::b::engine_error::EngineError;
use crate::p::impl_drop_for_engine::a::shutdown_report::ShutdownReport;
use log::warn;
use std::marker::Send;
use std::marker::Sync;
use std::ops::Drop;
use std::result::Result::Err;
use crate::a::abort_step::AbortStep;
impl<D, T, E, V, R, OE> Drop for Engine<D, T, E, V, R, OE>
where
    D: Send + 'static,
    T: Send + Sync + 'static,
    E: Send + Sync + 'static,
    V: AbortStep + Send + 'static,
    R: Send + 'static,
    OE: Send + 'static,
{
    fn drop(&mut self) {
        if let Err(e) = self.shutdown() {
            log::warn!("engine shutdown during drop: {e}");
        }
    }
}
