use crate::j::cpu_subengine::CpuSubengine;
use crate::a::device_class::DeviceClass;
use crate::b::device_counters::DeviceCounters;
use crate::r::impl_resident_stats::b::device_stats::DeviceStats;
use crate::o::encode_runner::EncodeRunner;
use crate::h::encoder_profiles::EncoderProfiles;
use crate::c::model_descriptor::ModelDescriptor;
use crate::r::impl_resident_stats::a::op_class::OpClass;
use crate::b::resident_task_error::ResidentTaskError;
use crate::n::step_closer::StepCloser;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::load_gpu_encoder::tests::e5_descriptor::e5_descriptor;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::load_gpu_encoder::tests::e5_subengine::e5_subengine;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::load_gpu_encoder::tests::embed_rows::embed_rows;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::load_gpu_encoder::tests::test_closer::test_closer;
use crate::d::ram_data::RamData::Floats;
use std::clone::Clone;
use std::iter::Iterator;
use std::ops::Index;
use std::ops::Mul;
use std::option::Option::None;
use std::result::Result::Ok;
use std::sync::Arc;

#[test]
fn embedding_of_a_passage_is_a_unit_vector() {
    let sub = e5_subengine();
    let runner = EncodeRunner {
        sub: Arc::clone(&sub),
        closer: test_closer(),
        dimension: 384,
        profiles: None,
    };
    let outputs = embed_rows(&runner, &sub, &[&["passage: Hallo"]]);
    let Ok(Floats(vector)) = &outputs[0] else {
        panic!("embedding must succeed: {:?}", outputs[0]);
    };
    assert_eq!(vector.len(), e5_descriptor().dimension);
    assert_eq!(vector.len(), 384);
    let norm = vector.iter().map(|v| v * v).sum::<f32>().sqrt();
    assert!((norm - 1.0).abs() <= 1e-4, "norm {norm}");
    assert_eq!(
        runner.closer.counters.snapshot().ops, vec![(DeviceClass::Cpu,
        OpClass::Embedding, 1)]
    );
}
