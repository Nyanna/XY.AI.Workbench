use crate::k::cpu_context::CpuContext;
use crate::c::cpu_error::CpuError;
use crate::j::cpu_subengine::CpuSubengine;
use crate::e::model_entry::ModelEntry;
use crate::a::model_id::ModelId;
use crate::d::text_preprocessor::TextPreprocessor;
use crate::a::lock::lock;
use std::clone::Clone;
use std::result::Result;
use crate::c::cpu_error::CpuError::UnknownModel;

impl<'a> CpuContext<'a> {
    /// The model's text preprocessor; identity if the model has no external normalizer.
    pub(crate) fn preprocessor(&self, model: &ModelId) -> Result<TextPreprocessor, CpuError> {
        lock(&self.sub.entries)
            .get(model)
            .map(|e| e.preprocessor.clone())
            .ok_or_else(|| UnknownModel(model.clone()))
    }
}
