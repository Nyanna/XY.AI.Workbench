use crate::a::operation_kind::OperationKind;
use crate::a::task_id::TaskId;
use crate::d::ram_data::RamData;
use crate::f::batch_runner::BatchRunner;
use crate::f::step_output::StepOutput;
use crate::g::chain_input::ChainInput;
use crate::k::cpu_context::CpuContext;
use crate::t::device_class::DeviceClass;
use crate::t::op_class::OpClass;
use crate::t::resident_fixtures::e5_model::e5_model;
use crate::t::resident_fixtures::e5_subengine::e5_subengine;
use crate::t::resident_fixtures::embed_task::embed_task;
use crate::t::resident_fixtures::exec_batch::exec_batch;
use crate::t::resident_fixtures::single_step::single_step;
use crate::t::resident_fixtures::task_output::task_output;
use crate::t::resident_fixtures::test_closer::test_closer;
use crate::t::resident_fixtures::test_lane::test_lane;
use crate::t::tokenize_runner::TokenizeRunner;
use std::sync::Arc;
#[test]
fn tokenization_prepends_the_prefix_and_cuts_to_max_seq_len() {
    let long = "Rust is a systems programming language focused on safety and speed.";
    let data = embed_task(&["Hallo", long], None);
    let texts = ChainInput::Data(
        StepOutput::Ram(RamData::TextList(vec!["Hallo".into(), long.into(),])),
    );
    let (full, full_task) = single_step(
        &data,
        TaskId(1),
        OperationKind::Tokenization,
        texts.clone(),
    );
    let (mut short, short_task) = single_step(
        &data,
        TaskId(2),
        OperationKind::Tokenization,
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
        task_output(& full_task), Ok(RamData::TokenSequences(vec![hallo.clone(), sentence
        .clone()]))
    );
    let Ok(RamData::TokenSequences(cut)) = task_output(&short_task) else {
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
