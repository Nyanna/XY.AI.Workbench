use crate::g::kernel_register::KernelRegister;
use crate::a::lifecycle_config::LifecycleConfig;
use crate::b::lifecycle_error::LifecycleError;
use crate::d::resource_registry::ResourceRegistry;
use crate::i::register_resource::register_resource::register_resource;
use std::clone::Clone;
use std::marker::Send;
use std::marker::Sync;
use std::ops::Fn;
use std::result::Result::Err;
use std::result::Result;
use std::string::String;
use std::string::ToString;
use std::sync::Arc;
use std::sync::atomic::AtomicUsize;
use std::sync::atomic::Ordering;
use std::time::Duration as D;
use std::time::Duration;

#[test]
fn resource_registration() {
    use std::time::Duration as D;
    let registry: ResourceRegistry<KernelRegister> = ResourceRegistry::new(
        crate::a::lifecycle_config::LifecycleConfig::new(
                D::from_secs(1),
                D::from_secs(2),
                D::from_millis(10),
            )
            .unwrap(),
    );
    let created = Arc::new(AtomicUsize::new(0));
    let c = created.clone();
    let factory: Arc<dyn Fn() -> Result<KernelRegister, String> + Send + Sync> = Arc::new(move ||
    {
        c.fetch_add(1, Ordering::SeqCst);
        Err("no device".to_string())
    });
    register_resource(&registry, factory.clone()).unwrap();
    assert_eq!(created.load(Ordering::SeqCst), 0);
    assert!(
        matches!(register_resource(& registry, factory),
        Err(LifecycleError::AlreadyRegistered(_)))
    );
}
