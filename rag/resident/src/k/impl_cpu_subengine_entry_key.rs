use crate::c::cpu_error::CpuError;
use crate::j::cpu_subengine::CpuSubengine;
use crate::e::model_entry::ModelEntry;
use crate::a::model_id::ModelId;
use crate::a::resource_key::ResourceKey;
use crate::a::lock::lock;
use std::clone::Clone;
use std::result::Result;
use crate::c::cpu_error::CpuError::UnknownModel;

impl CpuSubengine {
    pub(crate) fn entry_key(
        &self,
        model: &ModelId,
        key_of: fn(&ModelEntry) -> &ResourceKey,
    ) -> Result<ResourceKey, CpuError> {
        lock(&self.entries)
            .get(model)
            .map(|e| key_of(e).clone())
            .ok_or_else(|| UnknownModel(model.clone()))
    }
}
