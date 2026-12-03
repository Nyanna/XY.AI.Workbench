use crate::a::d_type::DType;
use crate::a::device_kind::DeviceKind;
use crate::a::index_id::IndexId;
use crate::a::operation_kind::OperationKind;
use crate::a::scoring::Scoring;
use crate::d::ram_data::RamData;
use crate::d::scope::Scope;
use crate::f::batch_runner::BatchRunner;
use crate::f::step_output::StepOutput;
use crate::g::chain_input::ChainInput;
use crate::t::impl_batch_runner_for_gpu_score_runner::tests::score_rig_fn::score_rig;
use crate::t::impl_batch_runner_for_gpu_score_runner::tests::similarity_step_of::similarity_step_of;
use crate::t::resident_engine_types::ResidentStep;
use crate::t::resident_fixtures::exec_batch::exec_batch;
use crate::t::resident_fixtures::gpu_lane::gpu_lane;
use crate::t::resident_fixtures::task_output::task_output;
use crate::t::resident_task_error::ResidentTaskError;
use crate::t::similarity_step::similarity_step;
use std::fs;

fn broken(case: usize, id: u64) -> (ResidentStep, crate::t::resident_engine_types::ResidentTaskHandle) {
    let mut query = vec![0.5; 384];
    if case == 0 {
        query = vec![1.0; 3];
    }
    let (mut step, task) = similarity_step_of(Scoring::Cosine, &query, id);
    let operation = &mut step.step.node.operation;
    match case {
        1 => operation.config.scorer = Some("Manhattan".into()),
        2 => operation.descriptor.params.requirements.index = Some(IndexId("other".into())),
        3 => operation.config.scope = Some(Scope::Prefix { bytes: vec![1] }),
        4 => step.step.node.input = ChainInput::Data(StepOutput::Ram(RamData::TextList(vec![]))),
        _ => {}
    }
    (step, task)
}

/// The failure without the device it happened on.
fn on_the_cpu(error: ResidentTaskError) -> ResidentTaskError {
    match error {
        ResidentTaskError::Op { kind, reason, .. } => {
            ResidentTaskError::Op { kind, device: DeviceKind::Cpu, reason }
        }
        other => other,
    }
}

#[test]
fn contract_errors_match_the_cpu_reference() {
    let rig = score_rig("gpu-score-contract", 5, DType::F16);
    let (_backend, mut lane) = gpu_lane();
    for case in 0..5 {
        let (step, task) = broken(case, 1);
        let mut batch = exec_batch(vec![step], None);
        rig.runner.run(&mut lane, &mut batch);
        let gpu = task_output(&task).expect_err("the step must fail");
        let (reference, _) = broken(case, 2);
        let cpu = similarity_step(&rig.store, &reference).expect_err("the reference must fail");
        if let ResidentTaskError::Op { kind, device, .. } = &gpu {
            assert_eq!((*kind, *device), (OperationKind::Similarity, DeviceKind::Gpu), "case {case}");
        }
        assert_eq!(on_the_cpu(gpu), cpu, "case {case}");
    }
    assert!(rig.runner.closer.counters.snapshot().ops.is_empty());
    assert_eq!(*rig.runner.in_flight.lock().unwrap(), 0);
    let _ = fs::remove_dir_all(&rig.dir);
}
