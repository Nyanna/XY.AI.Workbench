use crate::e::init_request::InitRequest;
use crate::a::lifecycle_config::LifecycleConfig;
use crate::b::lifecycle_error::LifecycleError;
use crate::d::resource_registry::ResourceRegistry;
#[cfg(test)]
use crate::g::impl_resource_registry_is_loaded::tests::config_resource::configResource;
use std::convert::Into;
use std::result::Result::Err;
use std::time::Instant;

#[test]
fn unknown_key_errors() {
    let registry: ResourceRegistry<u32> = ResourceRegistry::new(configResource());
    let now = Instant::now();
    assert_eq!(
        registry.set_enabled("x", false), Err(LifecycleError::UnknownResource("x"
        .into()))
    );
    assert_eq!(
        registry.report_failure("x", 1, "r", now),
        Err(LifecycleError::UnknownResource("x".into()))
    );
    assert!(matches!(registry.request_init("x", 1, now), InitRequest::Unavailable));
    assert!(! registry.is_available("x"));
}
