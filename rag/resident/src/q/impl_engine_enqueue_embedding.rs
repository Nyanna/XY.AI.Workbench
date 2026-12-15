use crate::a::abort_step::AbortStep;
use crate::o::engine::Engine;
use crate::b::engine_error::EngineError;
use crate::l::engine_step::EngineStep;
use crate::a::resource_kind::ResourceKind;
use crate::f::task::Task;
use crate::a::task_params::TaskParams;
use std::clone::Clone;
use std::convert::From;
use std::marker::Send;
use std::marker::Sync;
use std::option::Option::Some;
use std::result::Result;
use crate::a::resource_kind::ResourceKind::Tokenizer;

impl<D, T, E, V, R, OE> Engine<D, T, E, V, R, OE>
where
    D: Send + 'static,
    T: Send + Sync + 'static,
    E: Send + Sync + 'static,
    V: AbortStep + Send + 'static,
    R: Send + 'static,
    OE: Send + 'static, {
    /// Embedding task. `data` must resolve (via the TaskResolver) to an Embedding task.
    pub(crate) fn enqueue_embedding(
        &self,
        data: D,
        params: TaskParams,
    ) -> Result<Task<D, T, E>, EngineError> {
        self.submit(data, params, Some(Tokenizer))
    }
}
