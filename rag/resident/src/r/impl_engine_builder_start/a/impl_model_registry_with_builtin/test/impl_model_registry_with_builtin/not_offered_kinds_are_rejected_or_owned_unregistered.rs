use crate::a::device_handle::DeviceHandle;
use crate::c::index_segment::IndexSegment;
use crate::d::loaded_encoder::LoadedEncoder;
use crate::a::model_id::ModelId;
use crate::a::queue_kind::QueueKind;
use crate::h::queue_registrations::QueueRegistrations;
use crate::g::registration::Registration;
use crate::a::resource_kind::ResourceKind;
#[cfg(test)]
use crate::r::impl_engine_builder_start::a::impl_model_registry_with_builtin::impl_model_registry_with_builtin::tests::rig_subengine::RigSubengine;
use crate::f::subengine::Subengine;
use crate::d::subengine_config::SubengineConfig;
use crate::i::subengine_core::SubengineCore;
use crate::b::subengine_error::SubengineError;
#[cfg(test)]
use crate::r::impl_engine_builder_start::a::impl_model_registry_with_builtin::impl_model_registry_with_builtin::tests::config_subengine::configSubengine;
#[cfg(test)]
use crate::r::impl_engine_builder_start::a::impl_model_registry_with_builtin::impl_model_registry_with_builtin::tests::real_encoder::real_encoder;
#[cfg(test)]
use crate::r::impl_engine_builder_start::a::impl_model_registry_with_builtin::impl_model_registry_with_builtin::tests::rig_subengine_fn::rigSubengine;
#[cfg(test)]
use crate::r::impl_engine_builder_start::a::impl_model_registry_with_builtin::impl_model_registry_with_builtin::tests::segment_subengine::segmentSubengine;
use std::option::Option::None;
use std::result::Result::Err;

#[test]
fn not_offered_kinds_are_rejected_or_owned_unregistered() {
    let mut cfg = configSubengine("cpu0", DeviceHandle::Cpu);
    cfg.offers = vec![ResourceKind::Encoder];
    let r = rigSubengine(cfg);
    assert!(
        matches!(r.core.adopt_index_segment(segmentSubengine("i", 0, 2)),
        Err(SubengineError::Incompatible(_)))
    );
    r.core.adopt_scorer();
    r.core.activate().unwrap();
    assert!(r.regs.entries(QueueKind::Cpu).is_empty());
    assert!(! r.core.is_loaded(ResourceKind::Scorer, None));
    let mut cfg = configSubengine("cpu1", DeviceHandle::Cpu);
    cfg.offers = vec![ResourceKind::Scorer];
    let r = rigSubengine(cfg);
    assert!(
        matches!(r.core.adopt_encoder(ModelId::new("m"), real_encoder()),
        Err(SubengineError::Incompatible(_)))
    );
    assert!(r.core.encoder(& ModelId::new("m")).is_none());
}
