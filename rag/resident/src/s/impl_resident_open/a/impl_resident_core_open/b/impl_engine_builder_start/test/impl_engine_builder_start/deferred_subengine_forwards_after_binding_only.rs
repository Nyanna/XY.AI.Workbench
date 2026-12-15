use crate::c::capability_set::CapabilitySet;
use crate::g::deferred_subengine::DeferredSubengine;
use crate::a::model_id::ModelId;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::impl_engine_builder_start::tests::probe::Probe;
use crate::a::queue_kind::QueueKind;
use crate::a::resource_kind::ResourceKind;
use crate::f::subengine::Subengine;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::impl_engine_builder_start::tests::new_log_engine::new_logEngine;
use std::clone::Clone;
use std::option::Option::None;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::string::ToString;
use std::sync::Arc;
use std::sync::atomic::Ordering;
use crate::a::queue_kind::QueueKind::Cpu;
use crate::a::resource_kind::ResourceKind::Tokenizer;
use std::sync::atomic::Ordering::SeqCst;

#[test]
fn deferred_subengine_forwards_after_binding_only() {
    let log = new_logEngine();
    let probe = Arc::new(
        Probe::new("cpu", Cpu, &[Tokenizer], &log),
    );
    let wrapper = DeferredSubengine::new("cpu".to_string());
    assert_eq!(wrapper.name(), "cpu");
    assert_eq!(wrapper.start(), Err("nicht gebunden".to_string()));
    assert_eq!(wrapper.activate(), Err("nicht gebunden".to_string()));
    assert!(wrapper.offers().is_empty());
    assert!(wrapper.capabilities().is_empty());
    assert!(! wrapper.is_loaded(ResourceKind::Index, None));
    wrapper.bind(probe.clone());
    assert_eq!(wrapper.offers(), [ResourceKind::Tokenizer]);
    assert_eq!(wrapper.capabilities().len(), 1);
    assert_eq!(wrapper.start(), Ok(()));
    assert_eq!(wrapper.activate(), Ok(()));
    assert_eq!(probe.activations(), 1);
    probe.loaded.store(true, SeqCst);
    assert!(wrapper.is_loaded(ResourceKind::Index, None));
    wrapper.unbind();
    assert_eq!(wrapper.start(), Err("nicht gebunden".to_string()));
}
