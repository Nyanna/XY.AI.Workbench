use crate::a::abort_step::AbortStep;
use crate::o::engine::Engine;
use crate::l::engine_step::EngineStep;
use crate::a::index_id::IndexId;
use std::clone::Clone;
use std::convert::From;
use std::iter::Iterator;
use std::marker::Send;
use std::marker::Sync;
use std::vec::Vec;

impl<D, T, E, V, R, OE> Engine<D, T, E, V, R, OE>
where
    D: Send + 'static,
    T: Send + Sync + 'static,
    E: Send + Sync + 'static,
    V: AbortStep + Send + 'static,
    R: Send + 'static,
    OE: Send + 'static, {
    /// Registered IDs in registration order.
    pub(crate) fn index_ids(&self) -> Vec<IndexId> {
        self.indexes.iter().map(|(id, _)| id.clone()).collect()
    }
}
