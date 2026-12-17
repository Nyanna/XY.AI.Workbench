use crate::k::cpu_context::CpuContext;
use crate::c::cpu_error::CpuError;
use crate::j::cpu_subengine::CpuSubengine;
use crate::d::lease_resource::LeaseResource;
use crate::d::loaded_encoder::LoadedEncoder;
use crate::a::model_id::ModelId;
use crate::d::resource_registry::ResourceRegistry;
use crate::g::acquire::acquire::acquire;
use crate::f::encoder_key_of::encoder_key_of;
use std::result::Result;

impl<'a> CpuContext<'a> {
    pub(crate) fn encoder(&self, model: &ModelId) -> Result<LeaseResource<LoadedEncoder>, CpuError> {
        let key = self.sub.entry_key(model, encoder_key_of)?;
        acquire(&self.sub.encoders, &key)
    }
}
