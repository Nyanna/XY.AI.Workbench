use crate::a::lifecycle_config::LifecycleConfig;
use crate::b::lifecycle_error::LifecycleError;
use crate::d::resource_registry::ResourceRegistry;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_subengine_loop_new::tests::test_handle::TestHandle;
use std::sync::Arc;
use std::time::Duration;

pub(crate) fn registry() -> Arc<ResourceRegistry<TestHandle>> {
    let config = LifecycleConfig::new(
            Duration::from_secs(60),
            Duration::from_secs(120),
            Duration::from_secs(30),
        )
        .unwrap();
    Arc::new(ResourceRegistry::new(config))
}
