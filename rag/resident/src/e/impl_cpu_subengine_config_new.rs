use crate::c::capability_set::CapabilitySet;
use crate::d::cpu_subengine_config::CpuSubengineConfig;
use crate::a::cpu_topology::CpuTopology;
use crate::a::lifecycle_config::LifecycleConfig;
use crate::b::lifecycle_error::LifecycleError;
use crate::a::resource_kind::ResourceKind;
use std::convert::Into;
use std::option::Option::None;
use std::string::String;
use std::time::Duration;

impl CpuSubengineConfig {
    pub(crate) fn new(name: impl Into<String>, topology: CpuTopology) -> Self {
        let lifecycle = LifecycleConfig::new(
                Duration::from_secs(30),
                Duration::from_secs(300),
                Duration::from_secs(5),
            )
            .expect("default lifecycle durations are ordered");
        Self {
            name: name.into(),
            topology,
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
