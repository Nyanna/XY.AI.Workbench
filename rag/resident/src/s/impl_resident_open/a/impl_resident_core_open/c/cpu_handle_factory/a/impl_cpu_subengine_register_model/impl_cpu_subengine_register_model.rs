use crate::c::cpu_error::CpuError;
use crate::j::cpu_subengine::CpuSubengine;
use crate::s::impl_resident_open::a::impl_resident_core_open::a::encoder_resource::EncoderResource;
use crate::b::lifecycle_error::LifecycleError;
use crate::d::loaded_encoder::LoadedEncoder;
use crate::c::loaded_tokenizer::LoadedTokenizer;
use crate::a::memory_class::MemoryClass;
use crate::c::model_descriptor::ModelDescriptor;
use crate::e::model_entry::ModelEntry;
use crate::a::model_id::ModelId;
use crate::e::model_registry::ModelRegistry;
use crate::s::impl_resident_open::a::impl_resident_core_open::a::model_setup::ModelSetup;
use crate::b::normalization_params::NormalizationParams;
use crate::e::normalizer_loader::NormalizerLoader;
use crate::a::resource_key::ResourceKey;
use crate::d::resource_registry::ResourceRegistry;
use crate::d::text_preprocessor::TextPreprocessor;
use crate::c::tokenizer_loader::TokenizerLoader;
use crate::a::lock::lock;
use crate::a::device_kind::DeviceKind as DeviceClass;
use std::clone::Clone;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::sync::Arc;
use crate::a::device_kind::DeviceKind::CpuKind;
use crate::a::memory_class::MemoryClass::Ram;
use crate::c::cpu_error::CpuError::AlreadyRegistered;
use crate::c::cpu_error::CpuError::InvalidConfig;

impl CpuSubengine {
    /// Registers the encoder and tokenizer resources of the model (RAM). Loads nothing.
    pub(crate) fn register_model(
        &self,
        model: ModelId,
        setup: ModelSetup,
    ) -> Result<(), CpuError> {
        let mut entries = lock(&self.entries);
        if entries.contains_key(&model) {
            return Err(AlreadyRegistered(model));
        }
        let preprocessor = TextPreprocessor::new(setup.external_normalizer);
        let encoder_key: ResourceKey = format!("enc:{model}");
        let tokenizer_key: ResourceKey = format!("tok:{model}");
        let encoder = self
            .models
            .encoder_resource(Arc::clone(&setup.descriptor), CpuKind);
        let tokenizer = TokenizerLoader::from_descriptor(&setup.descriptor)
            .with_normalization(
                Arc::new(
                    NormalizerLoader::new(setup.normalization, preprocessor.clone()),
                ),
            );
        self.encoders
            .register(encoder_key.clone(), Ram, encoder.loader)
            .map_err(|e| InvalidConfig(format!("{e:?}")))?;
        self.tokenizers
            .register(tokenizer_key.clone(), Ram, Arc::new(tokenizer))
            .map_err(|e| InvalidConfig(format!("{e:?}")))?;
        entries
            .insert(
                model,
                ModelEntry {
                    preprocessor,
                    encoder_key,
                    tokenizer_key,
                },
            );
        Ok(())
    }
}
