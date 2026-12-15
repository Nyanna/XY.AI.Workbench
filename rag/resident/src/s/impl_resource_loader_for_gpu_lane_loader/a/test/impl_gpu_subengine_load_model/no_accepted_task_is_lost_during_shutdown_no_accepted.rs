use crate::a::device_selection::DeviceSelection;
use crate::o::engine::Engine;
use crate::b::engine_error::EngineError;
use crate::l::engine_step::EngineStep;
use crate::b::index_write_request::IndexWriteRequest;
use crate::d::ram_data::RamData;
use crate::b::resident_config::ResidentConfig;
use crate::p::resident_core::resident_core::ResidentCore;
use crate::a::resident_error::ResidentError;
use crate::c::resident_task::ResidentTask;
use crate::b::resident_task_error::ResidentTaskError;
use crate::a::shutdown_report::ShutdownReport;
use crate::f::step_output::StepOutput;
use crate::f::task::Task;
use crate::a::task_error::TaskError;
use crate::a::task_params::TaskParams;
use crate::a::task_state::TaskState;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::impl_gpu_subengine_load_model::tests::core_config::core_config;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::impl_gpu_subengine_load_model::tests::embed_task::embed_task;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::impl_gpu_subengine_load_model::tests::wait_output::wait_output;
use std::clone::Clone;
use std::cmp::PartialEq;
use std::default::Default;
use std::fs;
use std::iter::IntoIterator;
use std::iter::Iterator;
use std::option::Option::None;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::sync::mpsc::channel;
use std::thread;
use std::time::Duration;
use std::vec::Vec;
use crate::a::device_selection::DeviceSelection::CpuOnly;
use crate::a::task_error::TaskError::Cancelled;
use crate::b::engine_error::EngineError::ShutDown;
use crate::d::ram_data::RamData::Floats;
use crate::f::step_output::StepOutput::Ram;
use std::fs::remove_dir_all;
use std::thread::scope;
use std::thread::sleep;

#[test]
fn no_accepted_task_is_lost_during_shutdownNoAccepted() {
    let config = core_config("core-shutdown", CpuOnly);
    let core = ResidentCore::open(&config)
        .unwrap_or_else(|e| panic!("open failed: {e}"));
    let text = ["Rust is a systems programming language."];
    let warm = core
        .engine
        .enqueue(embed_task(&text, None), TaskParams::default())
        .unwrap();
    assert!(wait_output(warm).is_ok(), "the warm-up task must succeed");
    let tasks: Vec<_> = scope(|s| {
        let (ready_tx, ready_rx) = channel();
        let handles: Vec<_> = (0..4)
            .map(|_| {
                let ready_tx = ready_tx.clone();
                let core = &core;
                let text = &text;
                s.spawn(move || {
                    let first = core.engine.enqueue(embed_task(text, None), TaskParams::default())
                        .expect("the first submission must be accepted before shutdown");
                    let mut accepted = vec![first];
                    ready_tx.send(()).unwrap();
                    drop(ready_tx);
                    while accepted.len() < 64 {
                        match core
                            .engine
                            .enqueue(embed_task(text, None), TaskParams::default())
                        {
                            Ok(task) => accepted.push(task),
                            Err(ShutDown) => break,
                            Err(other) => panic!("unexpected error: {other}"),
                        }
                        sleep(Duration::from_millis(1));
                    }
                    accepted
                })
            })
            .collect();
        drop(ready_tx);
        for _ in &handles {
            ready_rx.recv().expect("each submitter must accept a task before shutdown");
        }
        assert!(core.engine.shutdown().is_ok());
        handles.into_iter().flat_map(|h| h.join().unwrap()).collect()
    });
    assert!(!tasks.is_empty());
    for task in tasks {
        match wait_output(task.clone()) {
            Ok(Ram(Floats(vector))) => assert_eq!(vector.len(), 384),
            Err(Cancelled) => {}
            other => panic!("an accepted task must finish or be cancelled: {other:?}"),
        }
        assert!(
            task.state() == TaskState::Completed || task.state() == TaskState::Cancelled
        );
    }
    assert!(core.shutdown().is_ok());
    let _ = remove_dir_all(&config.index_dir);
}
