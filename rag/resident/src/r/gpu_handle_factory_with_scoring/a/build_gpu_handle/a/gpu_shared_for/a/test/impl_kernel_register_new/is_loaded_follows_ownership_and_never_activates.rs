use crate::c::index_segment::IndexSegment;
use crate::d::loaded_encoder::LoadedEncoder;
use crate::a::model_id::ModelId;
use crate::a::resource_kind::ResourceKind;
use crate::r::gpu_handle_factory_with_scoring::a::build_gpu_handle::a::gpu_shared_for::a::impl_kernel_register_new::tests::rig_subengine::RigSubengine;
use crate::f::subengine::Subengine;
use crate::i::subengine_core::SubengineCore;
use crate::b::subengine_error::SubengineError;
use crate::r::gpu_handle_factory_with_scoring::a::build_gpu_handle::a::gpu_shared_for::a::impl_kernel_register_new::tests::cpu_rig::cpu_rig;
use crate::r::gpu_handle_factory_with_scoring::a::build_gpu_handle::a::gpu_shared_for::a::impl_kernel_register_new::tests::real_encoder::real_encoder;
use crate::r::gpu_handle_factory_with_scoring::a::build_gpu_handle::a::gpu_shared_for::a::impl_kernel_register_new::tests::segment_subengine::segmentSubengine;
use crate::a::resource_kind::ResourceKind::Encoder;
use crate::a::resource_kind::ResourceKind::Index;
use crate::a::resource_kind::ResourceKind::Scorer;
use crate::a::resource_kind::ResourceKind::Tokenizer;
use std::clone::Clone;
use std::option::Option::None;
use std::option::Option::Some;

#[test]
fn is_loaded_follows_ownership_and_never_activates() {
    let r = cpu_rig();
    let m = ModelId::new("m");
    for kind in [
        Encoder,
        Scorer,
        Index,
        Tokenizer,
    ] {
        assert!(! r.core.is_loaded(kind, None));
    }
    r.core.adopt_encoder(m.clone(), real_encoder()).unwrap();
    r.core.adopt_index_segment(segmentSubengine("i", 0, 1)).unwrap();
    assert!(r.core.is_loaded(Encoder, Some(& m)));
    assert!(r.core.is_loaded(Encoder, None));
    assert!(! r.core.is_loaded(Encoder, Some(& ModelId::new("other"))));
    assert!(r.core.is_loaded(Index, None));
    assert!(! r.core.is_loaded(Tokenizer, None));
    assert!(! r.core.is_active());
    r.core.activate().unwrap();
    assert!(r.core.is_loaded(Tokenizer, None));
    assert!(! r.core.is_loaded(ResourceKind::Normalizer, None));
    assert!(! r.core.is_loaded(ResourceKind::CrossEncoder, None));
}
