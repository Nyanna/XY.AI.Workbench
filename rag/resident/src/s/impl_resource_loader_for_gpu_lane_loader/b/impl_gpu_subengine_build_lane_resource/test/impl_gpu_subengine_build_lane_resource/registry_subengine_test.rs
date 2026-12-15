use crate::d::built_encoder::BuiltEncoder;
use crate::c::encoder::Encoder;
use crate::a::encoder_build_error::EncoderBuildError;
use crate::c::model_descriptor::ModelDescriptor;
use crate::e::model_registry::ModelRegistry;
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::build_encoder::build_encoder;
use crate::a::device_kind::DeviceKind as DeviceClass;
use std::clone::Clone;
use std::string::ToString;
use std::sync::Arc;
use std::sync::atomic::AtomicUsize;
use std::sync::atomic::Ordering;
use crate::a::device_kind::DeviceKind::CpuKind;
use std::sync::atomic::Ordering::SeqCst;

pub(crate) fn registrySubengineTest(calls: &Arc<AtomicUsize>, source: Arc<ModelDescriptor>) -> ModelRegistry {
    let calls = Arc::clone(calls);
    let mut registry = ModelRegistry::new();
    registry
        .register_architecture(
            "custom",
            Arc::new(move |_d: &ModelDescriptor, _class: DeviceClass| {
                calls.fetch_add(1, SeqCst);
                build_encoder(&source, CpuKind)
                    .map(BuiltEncoder::into_encoder)
                    .map_err(|e| e.to_string())
            }),
        );
    registry
}
