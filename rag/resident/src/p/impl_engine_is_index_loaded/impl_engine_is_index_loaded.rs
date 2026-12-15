use crate::a::abort_step::AbortStep;
use crate::o::engine::Engine;
use crate::l::engine_step::EngineStep;
use crate::a::index_id::IndexId;
use crate::a::model_id::ModelId;
use crate::a::resource_kind::ResourceKind;
use crate::f::subengine::Subengine;
use crate::a::lock::lock;
use std::clone::Clone;
use std::convert::From;
use std::iter::Iterator;
use std::marker::Send;
use std::marker::Sync;
use std::option::Option::None;
use std::option::Option::Some;
use std::option::Option;
use crate::a::resource_kind::ResourceKind::Index;

impl<D, T, E, V, R, OE> Engine<D, T, E, V, R, OE>
where
    D: Send + 'static,
    T: Send + Sync + 'static,
    E: Send + Sync + 'static,
    V: AbortStep + Send + 'static,
    R: Send + 'static,
    OE: Send + 'static, {
    /// `None` if unknown. Otherwise whether any sub-engine reports an index as loaded.
    pub(crate) fn is_index_loaded(&self, id: &IndexId) -> Option<bool> {
        self.index(id)?;
        let engines = lock(&self.subengines).clone();
        Some(engines.iter().any(|s| s.is_loaded(Index, None)))
    }
}
