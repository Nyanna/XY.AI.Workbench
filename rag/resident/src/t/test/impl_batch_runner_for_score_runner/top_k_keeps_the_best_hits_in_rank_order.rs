use crate::a::entry_id::EntryId;
use crate::a::operation_kind::OperationKind;
use crate::a::task_id::TaskId;
use crate::d::ram_data::RamData;
use crate::f::batch_runner::BatchRunner;
use crate::f::step_output::StepOutput;
use crate::g::chain_input::ChainInput;
use crate::t::device_class::DeviceClass;
use crate::t::index_store::IndexStore;
use crate::t::op_class::OpClass;
use crate::t::resident_fixtures::e5_descriptor::e5_descriptor;
use crate::t::resident_fixtures::exec_batch::exec_batch;
use crate::t::resident_fixtures::scratch_dir::scratch_dir;
use crate::t::resident_fixtures::search_task::search_task;
use crate::t::resident_fixtures::single_step::single_step;
use crate::t::resident_fixtures::task_output::task_output;
use crate::t::resident_fixtures::test_closer::test_closer;
use crate::t::resident_fixtures::test_lane::test_lane;
use crate::t::score_runner::ScoreRunner;
use std::fs;
use std::sync::Arc;

#[test]
fn top_k_keeps_the_best_hits_in_rank_order() {
    let dir = scratch_dir("score-runner-top-k");
    let store = Arc::new(IndexStore::open(&dir, "docs", &e5_descriptor()).unwrap());
    let hits = vec![
        (EntryId(3), 0.1),
        (EntryId(4), f32::NAN),
        (EntryId(2), 0.9),
        (EntryId(1), 0.9),
        (EntryId(5), 0.5),
    ];
    let input = ChainInput::Data(StepOutput::Ram(RamData::HitList(hits)));
    let (top, top_task) = single_step(&search_task(3), TaskId(1), OperationKind::TopK, input);
    let runner = ScoreRunner { store: Arc::clone(&store), closer: test_closer() };
    runner.run(&mut test_lane(), &mut exec_batch(vec![top], None));
    assert_eq!(
        task_output(&top_task),
        Ok(RamData::HitList(vec![(EntryId(1), 0.9), (EntryId(2), 0.9), (EntryId(5), 0.5)]))
    );
    assert_eq!(runner.closer.counters.snapshot().ops, vec![(DeviceClass::Cpu, OpClass::TopK, 1)]);
    drop(store);
    let _ = fs::remove_dir_all(&dir);
}
