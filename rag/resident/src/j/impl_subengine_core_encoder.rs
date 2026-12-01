use crate::d::loaded_encoder::LoadedEncoder;
use crate::a::model_id::ModelId;
use crate::g::state_subengine::StateSubengine;
use crate::i::subengine_core::SubengineCore;
use crate::a::lock::lock;
use std::clone::Clone;
use std::cmp::PartialEq;
use std::iter::Iterator;
use std::option::Option;
use std::sync::Arc;

impl SubengineCore {
    pub(crate) fn encoder(&self, model: &ModelId) -> Option<Arc<LoadedEncoder>> {
        lock(&self.state)
            .encoders
            .iter()
            .find(|(m, _)| m == model)
            .map(|(_, e)| Arc::clone(e))
    }
}
