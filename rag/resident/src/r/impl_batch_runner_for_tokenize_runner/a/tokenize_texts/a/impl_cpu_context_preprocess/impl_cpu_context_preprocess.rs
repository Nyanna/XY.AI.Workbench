use crate::c::cpu_error::CpuError::Normalize;
use crate::k::cpu_context::CpuContext;
use crate::c::cpu_error::CpuError;
use crate::a::model_id::ModelId;
use crate::a::normalize_error::NormalizeError;
use crate::d::text_preprocessor::TextPreprocessor;
use std::borrow::Cow;
use std::result::Result;

impl<'a> CpuContext<'a> {
    pub(crate) fn preprocess<'t>(
        &self,
        model: &ModelId,
        text: &'t str,
    ) -> Result<Cow<'t, str>, CpuError> {
        self.preprocessor(model)?.apply(text).map_err(|e| Normalize(e.0))
    }
}
