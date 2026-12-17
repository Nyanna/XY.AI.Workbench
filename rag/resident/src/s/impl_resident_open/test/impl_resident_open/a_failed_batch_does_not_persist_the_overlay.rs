use crate::o::engine::Engine;
use crate::b::engine_error::EngineError;
use crate::l::engine_step::EngineStep;
use crate::a::entry_id::EntryId;
use crate::d::index::Index;
use crate::r::impl_resident_index_tree::a::index_report::IndexReport;
use crate::g::index_store::IndexStore;
use crate::q::resident::Resident;
use crate::b::resident_config::ResidentConfig;
use crate::p::resident_core::resident_core::ResidentCore;
use crate::a::resident_error::ResidentError;
use crate::c::resident_task::ResidentTask;
use crate::b::resident_task_error::ResidentTaskError;
use crate::a::shutdown_report::ShutdownReport;
use crate::a::stamp::Stamp;
use crate::f::step_output::StepOutput;
use crate::b::task_options::TaskOptions;
use crate::s::impl_resident_open::impl_resident_open::tests::temp_ingest::TempIngest;
use std::clone::Clone;
use std::default::Default;
use std::fs::create_dir;
use std::fs::write;
use std::result::Result::Err;

#[test]
fn a_failed_batch_does_not_persist_the_overlay() {
    let tmp = TempIngest::new();
    let root = tmp.0.join("sources");
    create_dir(&root).unwrap();
    write(root.join("a.txt"), "some text").unwrap();
    let config = tmp.config();
    let resident = Resident::open(config.clone()).unwrap();
    assert_eq!(
        resident.index_tree("docs", & root, TaskOptions::default()).unwrap()
        .entries_written, 1
    );
    let index = resident.core.store("docs").unwrap().index();
    let before = index.stamps();
    resident.core.engine.shutdown().unwrap();
    write(root.join("b.txt"), "more text").unwrap();
    let failure = resident.index_tree("docs", &root, TaskOptions::default());
    assert!(
        matches!(& failure, Err(ResidentError::Task(message)) if message
        .contains("overlay")), "{failure:?}"
    );
    assert_eq!(index.stamps(), before);
    assert!(! config.index_dir.join("docs.parquet").exists());
}
