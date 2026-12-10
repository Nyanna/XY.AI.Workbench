use crate::a::abort_step::AbortStep;
use crate::q::engine_builder::EngineBuilder;
use crate::d::index::Index;
use crate::a::index_id::IndexId;
use std::marker::Send;
use std::marker::Sync;
use std::sync::Arc;

impl<D, T, E, V, R, OE> EngineBuilder<D, T, E, V, R, OE>
where
    D: Send + 'static,
    T: Send + Sync + 'static,
    E: Send + Sync + 'static,
    V: Send + 'static,
    R: Send + 'static,
    OE: Send + 'static, {
    /// Registers a searchable index under a unique ID. Neither loads nor uses it.
    pub(crate) fn index(mut self, id: IndexId, index: Arc<dyn Index>) -> Self {
        self.indexes.push((id, index));
        self
    }
}
