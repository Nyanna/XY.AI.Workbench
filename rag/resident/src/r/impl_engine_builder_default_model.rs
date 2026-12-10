use crate::a::abort_step::AbortStep;
use crate::q::engine_builder::EngineBuilder;
use std::convert::Into;
use std::marker::Send;
use std::marker::Sync;
use std::option::Option::Some;
use std::string::String;

impl<D, T, E, V, R, OE> EngineBuilder<D, T, E, V, R, OE>
where
    D: Send + 'static,
    T: Send + Sync + 'static,
    E: Send + Sync + 'static,
    V: Send + 'static,
    R: Send + 'static,
    OE: Send + 'static, {
    /// Optional. Default model = the first `model()` call.
    pub(crate) fn default_model(mut self, model_id: impl Into<String>) -> Self {
        self.default_model = Some(model_id.into());
        self
    }
}
