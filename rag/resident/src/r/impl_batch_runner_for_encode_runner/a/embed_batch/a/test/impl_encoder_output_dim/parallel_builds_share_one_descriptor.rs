use crate::d::built_encoder::BuiltEncoder;
use crate::c::encoder::Encoder;
use crate::a::encoder_build_error::EncoderBuildError;
use crate::r::impl_batch_runner_for_encode_runner::a::embed_batch::a::impl_encoder_output_dim::tests::fixture_encoder::FixtureEncoder;
use crate::c::model_descriptor::ModelDescriptor;
use crate::r::impl_batch_runner_for_encode_runner::a::embed_batch::a::impl_encoder_output_dim::tests::proj_out::PROJ_OUT;
use crate::g::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::build_encoder::build_encoder;
use crate::r::impl_batch_runner_for_encode_runner::a::embed_batch::a::impl_encoder_output_dim::tests::with_projection::with_projection;
use crate::a::device_kind::DeviceKind::Cpu;
use std::iter::IntoIterator;
use std::iter::Iterator;
use std::thread::scope;
use std::vec::Vec;

#[test]
fn parallel_builds_share_one_descriptor() {
    let fx = with_projection();
    let handles: Vec<_> = scope(|s| {
        let joins: Vec<_> = (0..4)
            .map(|_| {
                s.spawn(|| {
                    let b = build_encoder(&fx.desc, Cpu).unwrap();
                    b.encoder().output_dim()
                })
            })
            .collect();
        joins.into_iter().map(|j| j.join().unwrap()).collect()
    });
    assert_eq!(handles, vec![PROJ_OUT; 4]);
}
