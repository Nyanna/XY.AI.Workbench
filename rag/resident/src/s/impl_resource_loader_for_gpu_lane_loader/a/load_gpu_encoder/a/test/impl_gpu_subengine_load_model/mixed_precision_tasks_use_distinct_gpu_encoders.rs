use super::e5_descriptor::e5_descriptor;
use super::gpu_e5_subengine::gpu_e5_subengine;
use super::gpu_runner::gpu_runner;
use super::scratch_dir_scratch_dir::scratch_dirScratchDir;
use super::token_steps::token_steps;
use crate::a::d_type_d::DTypeD::{F16, F32};
use crate::a::device_class::DeviceClass::Gpu;
use crate::a::fingerprint::Fingerprint;
use crate::a::launch::Launch::Pending;
use crate::a::model_id::ModelId;
use crate::a::precision::Precision;
use crate::c::precision_profile::PrecisionProfile;
use crate::d::ram_data::RamData::Floats;
use crate::e::calibration_record::CalibrationRecord;
use crate::f::batch_runner::BatchRunner;
use crate::h::encoder_profiles::EncoderProfiles;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::load_gpu_encoder::load_gpu_encoder;
use super::gpu_lane_gpu_lane::gpu_laneGpuLane;
use super::task_output::task_output;
use std::fs::remove_dir_all;
use std::sync::Arc;
use super::exec_batch_fn::exec_batch;
use crate::r::impl_resident_stats::a::op_class::OpClass::Embedding;
#[test]
fn mixed_precision_tasks_use_distinct_gpu_encoders() {
    let (_manager, sub) = gpu_e5_subengine(true);
    let dir = scratch_dirScratchDir("mixed-precision-encoder");
    let mut runner = gpu_runner(&sub);
    let mut half = e5_descriptor();
    half.compute_dtypes.gpu = F16;
    let half_id = ModelId("e5-mixed-test-f16".into());
    sub.register_model(half_id.clone(), Arc::new(half)).unwrap();
    load_gpu_encoder(&sub, &half_id).unwrap();
    runner.encoders.push((F16, half_id));
    let descriptor = Arc::new(e5_descriptor());
    let fp = Fingerprint::detect("gpu", &descriptor.model_id, "test", None);
    let profiles = EncoderProfiles::new(dir.clone(), fp, descriptor, true).unwrap();
    profiles
        .cache
        .activate(|fingerprint| {
            let profiles = [(0, "f16"), (127, "incompatible"), (254, "f32")]
                .into_iter()
                .map(|(level, dtype)| PrecisionProfile {
                    position: Precision::new(level),
                    config: [("encoder_compute".into(), dtype.into())]
                        .into_iter()
                        .collect(),
                })
                .collect();
            Ok(CalibrationRecord {
                fingerprint: fingerprint.clone(),
                profiles,
                unstable: false,
                discarded: Vec::new(),
                pruned: Vec::new(),
            })
        })
        .unwrap();
    let (dtype, _, _, count) = profiles.select(Precision::new(127)).unwrap();
    assert_eq!((dtype, count), (F32, 2));
    runner.profiles = Some(profiles);
    let rows = ["passage: The same input goes through two encoder configurations."];
    let (mut steps, tasks, pad) = token_steps(&[&rows, &rows]);
    steps[0].step.node.operation.config.precision = Some(Precision::FASTEST);
    steps[1].step.node.operation.config.precision = Some(Precision::MOST_PRECISE);
    let mut batch = exec_batch(steps, Some(pad));
    let (_backend, mut lane) = gpu_laneGpuLane();
    assert_eq!(runner.run(& mut lane, & mut batch), Pending);
    {
        let pending = runner.pending.lock().unwrap();
        let dispatched = pending.values().next().unwrap();
        let actual: Vec<_> = dispatched
            .leases
            .iter()
            .map(|lease| lease.handle.encoder.model.compute_dtype())
            .collect();
        assert_eq!(actual, [F16, F32]);
        let positions: Vec<_> = dispatched
            .groups
            .iter()
            .map(|(positions, _)| positions.as_slice())
            .collect();
        assert_eq!(positions, [& [0] [..], & [1] [..]]);
    }
    lane.record_event().unwrap().wait().unwrap();
    runner.collect(&mut lane, batch, Ok(()));
    let (Ok(Floats(fast)), Ok(Floats(precise))) = (
        task_output(&tasks[0]),
        task_output(&tasks[1]),
    ) else {
        panic!("both measured GPU encoders must execute");
    };
    assert_eq!(fast.len(), 384);
    assert_eq!(precise.len(), 384);
    let distance = fast
        .iter()
        .zip(precise)
        .map(|(&a, b)| (a - b).powi(2))
        .sum::<f32>()
        .sqrt();
    assert!(distance <= 0.02, "L2 deviation {distance}");
    assert_eq!(runner.closer.counters.snapshot().ops, [(Gpu(0), Embedding, 2)]);
    remove_dir_all(dir).unwrap();
}
