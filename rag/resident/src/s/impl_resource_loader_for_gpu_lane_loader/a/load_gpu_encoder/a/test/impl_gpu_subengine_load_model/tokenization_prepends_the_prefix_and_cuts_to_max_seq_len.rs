use crate::f::batch_runner::BatchRunner;
use crate::k::cpu_context::CpuContext;
use crate::c::cpu_error::CpuError;
use crate::j::cpu_subengine::CpuSubengine;
use crate::a::device_class::DeviceClass;
use crate::b::device_counters::DeviceCounters;
use crate::r::impl_resident_stats::b::device_stats::DeviceStats;
use crate::l::engine_step::EngineStep;
use crate::b::exec_batch::ExecBatch;
use crate::b::index_write_request::IndexWriteRequest;
use crate::e::lane::Lane;
use crate::a::launch::Launch;
use crate::d::lease_resource::LeaseResource;
use crate::c::loaded_tokenizer::LoadedTokenizer;
use crate::a::model_id::ModelId;
use crate::r::impl_resident_stats::a::op_class::OpClass;
use crate::h::op_meta::OpMeta;
use crate::e::operation_config::OperationConfig;
use crate::g::operation_node::OperationNode;
use crate::h::planned_operation::PlannedOperation;
use crate::c::resident_task::ResidentTask;
use crate::b::resident_task_error::ResidentTaskError;
use crate::n::step_closer::StepCloser;
use crate::i::step_payload::StepPayload;
use crate::f::task::Task;
use crate::a::task_id::TaskId;
use crate::o::tokenize_runner::TokenizeRunner;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::e5_model::e5_model;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::e5_subengine::e5_subengine;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::embed_task::embed_task;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::exec_batch_fn::exec_batch;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::single_step::single_step;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::task_output::task_output;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::test_closer::test_closer;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::test_lane::test_lane;
use crate::g::chain_input::ChainInput::Data;
use crate::a::operation_kind::OperationKind::Tokenization;
use crate::d::ram_data::RamData::TextList;
use crate::d::ram_data::RamData::TokenSequences;
use crate::f::step_output::StepOutput::Ram;
use std::clone::Clone;
use std::convert::Into;
use std::iter::Iterator;
use std::ops::Fn;
use std::ops::Index;
use std::option::Option::None;
use std::option::Option::Some;
use std::result::Result::Ok;
use std::sync::Arc;
use std::vec::Vec;

#[test]
fn tokenization_prepends_the_prefix_and_cuts_to_max_seq_len() {
    let long = "Rust is a systems programming language focused on safety and speed.";
    let data = embed_task(&["Hallo", long], None);
    let texts = Data(
        Ram(TextList(vec!["Hallo".into(), long.into(),])),
    );
    let (full, full_task) = single_step(
        &data,
        TaskId(1),
        Tokenization,
        texts.clone(),
    );
    let (mut short, short_task) = single_step(
        &data,
        TaskId(2),
        Tokenization,
        texts,
    );
    assert_eq!(full.step.node.operation.config.prefix.as_deref(), Some("passage: "));
    short.step.node.operation.config.max_seq_len = Some(4);
    let sub = e5_subengine();
    let runner = TokenizeRunner {
        sub: Arc::clone(&sub),
        closer: test_closer(),
    };
    let mut lane = test_lane();
    let mut batch = exec_batch(vec![full, short], None);
    runner.run(&mut lane, &mut batch);
    let ctx = CpuContext::new(&sub, &lane);
    let lease = ctx.tokenizer(&e5_model()).unwrap();
    let encode = |text: &str| -> Vec<u32> {
        lease.handle().tokenizer().encode(text, true).unwrap().get_ids().to_vec()
    };
    let hallo = encode("passage: Hallo");
    let sentence = encode(&format!("passage: {long}"));
    assert!(sentence.len() > 4);
    assert_eq!(
        task_output(& full_task), Ok(TokenSequences(vec![hallo.clone(), sentence
        .clone()]))
    );
    let Ok(TokenSequences(cut)) = task_output(&short_task) else {
        panic!("tokenization must succeed");
    };
    for (cut, full) in cut.iter().zip([&hallo, &sentence]) {
        assert!(full.len() > 4);
        assert_eq!(cut.len(), 4);
        assert_eq!(cut[..3], full[..3]);
        assert_eq!(cut[3], * full.last().unwrap());
    }
    assert_eq!(
        runner.closer.counters.snapshot().ops, vec![(DeviceClass::Cpu,
        OpClass::Tokenization, 2)]
    );
}
