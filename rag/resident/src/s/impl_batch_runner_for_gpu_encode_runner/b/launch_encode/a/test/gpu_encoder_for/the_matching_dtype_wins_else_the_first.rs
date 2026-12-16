use crate::a::d_type_d::DTypeD;
use crate::a::model_id::ModelId;
use crate::s::impl_batch_runner_for_gpu_encode_runner::b::launch_encode::a::gpu_encoder_for::gpu_encoder_for;
use std::option::Option::None;
use std::option::Option::Some;

#[test]
fn the_matching_dtype_wins_else_the_first() {
    let encoders = vec![(DTypeD::F32, ModelId::new("e5")), (DTypeD::F16, ModelId::new("e5@F16"))];
    assert_eq!(gpu_encoder_for(&encoders, Some(DTypeD::F16)), Some(&ModelId::new("e5@F16")));
    assert_eq!(gpu_encoder_for(&encoders, Some(DTypeD::F32)), Some(&ModelId::new("e5")));
    assert_eq!(gpu_encoder_for(&encoders, Some(DTypeD::BF16)), Some(&ModelId::new("e5")));
    assert_eq!(gpu_encoder_for(&encoders, None), Some(&ModelId::new("e5")));
    assert_eq!(gpu_encoder_for(&[], Some(DTypeD::F32)), None);
}
