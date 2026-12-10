use crate::e::init_request::InitRequest;
use crate::d::lease_resource::LeaseResource;
use crate::a::lifecycle_config::LifecycleConfig;
use crate::b::lifecycle_error::LifecycleError;
use crate::d::load_ticket::LoadTicket;
use crate::a::memory_class::MemoryClass;
use crate::b::normalization_params::NormalizationParams;
use crate::e::normalizer_loader::NormalizerLoader;
use crate::b::resolved_normalization::ResolvedNormalization;
use crate::d::resource_registry::ResourceRegistry;
use crate::d::text_preprocessor::TextPreprocessor;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::cpu_handle_factory::a::impl_cpu_subengine_register_model::a::impl_text_preprocessor_new::tests::all_steps::all_steps;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::cpu_handle_factory::a::impl_cpu_subengine_register_model::a::impl_text_preprocessor_new::tests::same::same;
use std::convert::AsRef;
use std::option::Option::None;
use std::string::ToString;
use std::sync::Arc;
use std::time::Duration;
use std::time::Instant;

#[test]
fn loader_works_through_registry() {
    let config = LifecycleConfig::new(
            Duration::from_secs(10),
            Duration::from_secs(60),
            Duration::from_secs(5),
        )
        .unwrap();
    let registry: ResourceRegistry<ResolvedNormalization> = ResourceRegistry::new(
        config,
    );
    let loader = NormalizerLoader::new(all_steps(), TextPreprocessor::new(None));
    registry
        .register("normalizer".to_string(), MemoryClass::Ram, Arc::new(loader))
        .unwrap();
    assert!(! registry.is_loaded("normalizer"));
    let now = Instant::now();
    match registry.request_init("normalizer", 0, now) {
        InitRequest::Started(ticket) => ticket.run(now).unwrap(),
        _ => panic!("expected Started"),
    }
    match registry.request_init("normalizer", 1, now) {
        InitRequest::Ready(lease) => {
            assert!(same(* lease.handle().as_ref(), all_steps()));
            lease.release(now);
        }
        _ => panic!("expected Ready"),
    }
}
