use crate::k::cpu_context::CpuContext;
use crate::c::cpu_error::CpuError;
use crate::j::cpu_subengine::CpuSubengine;
use crate::d::lease_resource::LeaseResource;
use crate::c::loaded_tokenizer::LoadedTokenizer;
use crate::a::model_id::ModelId;
use crate::d::resource_registry::ResourceRegistry;
use crate::g::acquire::acquire::acquire;
use crate::f::tokenizer_key_of::tokenizer_key_of;
use std::result::Result;

impl<'a> CpuContext<'a> {
    pub(crate) fn tokenizer(
        &self,
        model: &ModelId,
    ) -> Result<LeaseResource<LoadedTokenizer>, CpuError> {
        let key = self.sub.entry_key(model, tokenizer_key_of)?;
        acquire(&self.sub.tokenizers, &key)
    }
}
