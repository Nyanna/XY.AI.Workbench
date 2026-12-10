use crate::a::abort_step::AbortStep;
use crate::o::engine::Engine;
use crate::l::engine_step::EngineStep;
use crate::d::index::Index;
use crate::a::index_id::IndexId;
use std::clone::Clone;
use std::cmp::PartialEq;
use std::convert::From;
use std::iter::Iterator;
use std::marker::Send;
use std::marker::Sync;
use std::option::Option;
use std::sync::Arc;

impl<D, T, E, V, R, OE> Engine<D, T, E, V, R, OE>
where
    D: Send + 'static,
    T: Send + Sync + 'static,
    E: Send + Sync + 'static,
    V: AbortStep + Send + 'static,
    R: Send + 'static,
    OE: Send + 'static, {
    pub(crate) fn index(&self, id: &IndexId) -> Option<Arc<dyn Index>> {
        self.indexes
            .iter()
            .find(|(known, _)| known == id)
            .map(|(_, index)| Arc::clone(index))
    }
}
