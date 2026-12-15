use crate::a::index_id::IndexId;
use crate::d::loaded_encoder::LoadedEncoder;
use crate::a::model_id::ModelId;
use crate::a::resource_kind::ResourceKind;
use crate::g::state_subengine::StateSubengine;
use crate::i::subengine_core::SubengineCore;
use crate::b::subengine_error::SubengineError;
use crate::a::lock::lock;
use std::clone::Clone;
use std::cmp::PartialEq;
use std::iter::Iterator;
use std::option::Option::None;
use std::option::Option::Some;
use std::result::Result::Ok;
use std::result::Result;
use std::sync::Arc;
use crate::a::resource_kind::ResourceKind::Encoder;

impl SubengineCore {
    /// Adopts an already loaded encoder; loads nothing.
    pub(crate) fn adopt_encoder(
        &self,
        model: ModelId,
        enc: Arc<LoadedEncoder>,
    ) -> Result<(), SubengineError> {
        self.require_offer(Encoder)?;
        let mut st = lock(&self.state);
        match st.encoders.iter_mut().find(|(m, _)| *m == model) {
            Some(slot) => slot.1 = enc,
            None => st.encoders.push((model.clone(), enc)),
        }
        if st.active {
            self.register(&st, Encoder, Some(&model), None);
        }
        Ok(())
    }
}
