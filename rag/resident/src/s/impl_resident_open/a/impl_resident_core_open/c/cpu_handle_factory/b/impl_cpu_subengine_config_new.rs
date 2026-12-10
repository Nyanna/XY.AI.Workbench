use crate::c::capability_set::CapabilitySet;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::cpu_handle_factory::a::cpu_subengine_config::CpuSubengineConfig;
use crate::a::lifecycle_config::LifecycleConfig;
use crate::b::lifecycle_error::LifecycleError;
use crate::a::resource_kind::ResourceKind;
use std::convert::Into;
use std::option::Option::None;
use std::string::String;
use std::time::Duration;

impl CpuSubengineConfig {
    pub(crate) fn new(name: impl Into<String>) -> Self {
        let lifecycle = LifecycleConfig::new(
                Duration::from_secs(30),
                Duration::from_secs(300),
                Duration::from_secs(5),
            )
            .expect("default lifecycle durations are ordered");
        Self {
            name: name.into(),
            lifecycle,
            extra_capabilities: CapabilitySet::new(),
            shared_capabilities: None,
            offers: vec![
                ResourceKind::Tokenizer, ResourceKind::Normalizer, ResourceKind::Encoder,
                ResourceKind::Scorer, ResourceKind::Index,
            ],
            calibration_threads: 1,
        }
    }
}

#[cfg(test)]
#[path = "test/impl_cpu_subengine_config_new.rs"]
mod tests;
