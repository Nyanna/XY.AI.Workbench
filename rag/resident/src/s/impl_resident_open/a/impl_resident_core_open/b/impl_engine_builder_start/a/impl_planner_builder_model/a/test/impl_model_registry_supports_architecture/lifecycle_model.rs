use crate::a::lifecycle_config::LifecycleConfig;
use crate::b::lifecycle_error::LifecycleError;
use crate::d::loaded_encoder::LoadedEncoder;
use crate::d::resource_registry::ResourceRegistry;
use std::time::Duration;

pub(crate) fn lifecycleModel() -> ResourceRegistry<LoadedEncoder> {
    let config = LifecycleConfig::new(
            Duration::from_secs(60),
            Duration::from_secs(120),
            Duration::from_secs(5),
        )
        .unwrap();
    ResourceRegistry::new(config)
}
