use crate::d::built_encoder::BuiltEncoder;
use crate::c::encoder::Encoder;
use crate::a::encoder_build_error::EncoderBuildError;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::impl_built_encoder_into_encoder::tests::fixture_encoder::FixtureEncoder;
use crate::c::model_descriptor::ModelDescriptor;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::impl_built_encoder_into_encoder::tests::proj_out::PROJ_OUT;
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::build_encoder::build_encoder;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::impl_built_encoder_into_encoder::tests::with_projection::with_projection;
use crate::a::device_kind::DeviceKind as DeviceClass;
use std::iter::IntoIterator;
use std::iter::Iterator;
use std::vec::Vec;

#[test]
fn parallel_builds_share_one_descriptor() {
    let fx = with_projection();
    let handles: Vec<_> = std::thread::scope(|s| {
        let joins: Vec<_> = (0..4)
            .map(|_| {
                s.spawn(|| {
                    let b = build_encoder(&fx.desc, DeviceClass::Cpu).unwrap();
                    b.encoder().output_dim()
                })
            })
            .collect();
        joins.into_iter().map(|j| j.join().unwrap()).collect()
    });
    assert_eq!(handles, vec![PROJ_OUT; 4]);
}
