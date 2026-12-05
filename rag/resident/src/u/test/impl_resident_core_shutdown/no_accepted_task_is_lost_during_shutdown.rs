use crate::a::task_error::TaskError;
use crate::a::task_params::TaskParams;
use crate::a::task_state::TaskState;
use crate::b::engine_error::EngineError;
use crate::d::ram_data::RamData;
use crate::f::step_output::StepOutput;
use crate::t::device_selection::DeviceSelection;
use crate::t::resident_fixtures::core_config::core_config;
use crate::t::resident_fixtures::embed_task::embed_task;
use crate::t::resident_fixtures::wait_output::wait_output;
use crate::u::resident_core::ResidentCore;
use std::fs;
use std::thread;
use std::time::Duration;
#[test]
fn no_accepted_task_is_lost_during_shutdown() {
    let config = core_config("core-shutdown", DeviceSelection::CpuOnly);
    let core = ResidentCore::open(&config)
        .unwrap_or_else(|e| panic!("open failed: {e}"));
    let text = ["Rust is a systems programming language."];
    let warm = core
        .engine
        .enqueue(embed_task(&text, None), TaskParams::default())
        .unwrap();
    assert!(wait_output(warm).is_ok(), "the warm-up task must succeed");
    let tasks: Vec<_> = thread::scope(|s| {
        let handles: Vec<_> = (0..4)
            .map(|_| {
                s.spawn(|| {
                    let mut accepted = Vec::new();
                    while accepted.len() < 64 {
                        match core
                            .engine
                            .enqueue(embed_task(&text, None), TaskParams::default())
                        {
                            Ok(task) => accepted.push(task),
                            Err(EngineError::ShutDown) => break,
                            Err(other) => panic!("unexpected error: {other}"),
                        }
                        thread::sleep(Duration::from_millis(1));
                    }
                    accepted
                })
            })
            .collect();
        thread::sleep(Duration::from_millis(30));
        assert!(core.engine.shutdown().is_ok());
        handles.into_iter().flat_map(|h| h.join().unwrap()).collect()
    });
    assert!(! tasks.is_empty());
    for task in tasks {
        match wait_output(task.clone()) {
            Ok(StepOutput::Ram(RamData::Floats(vector))) => assert_eq!(vector.len(), 384),
            Err(TaskError::Cancelled) => {}
            other => panic!("an accepted task must finish or be cancelled: {other:?}"),
        }
        assert!(
            task.state() == TaskState::Completed || task.state() == TaskState::Cancelled
        );
    }
    assert!(core.shutdown().is_ok());
    let _ = fs::remove_dir_all(&config.index_dir);
}
