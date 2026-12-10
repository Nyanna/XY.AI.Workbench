use crate::a::batch::Batch;
use crate::f::batch_runner::BatchRunner;
use crate::b::event_error::EventError;
use crate::b::exec_batch::ExecBatch;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::a::impl_gpu_lane_resource_new::impl_gpu_lane_resource_new::tests::gate_lane::GateLane;
use crate::e::lane::Lane;
use crate::a::lane_kind::LaneKind;
use crate::a::launch::Launch;
use crate::a::row_span::RowSpan;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::a::impl_gpu_lane_resource_new::impl_gpu_lane_resource_new::tests::run_log::RunLog;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::a::impl_gpu_lane_resource_new::impl_gpu_lane_resource_new::tests::test_payload::TestPayload;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::a::impl_gpu_lane_resource_new::impl_gpu_lane_resource_new::tests::test_runner::TestRunner;
use std::clone::Clone;
use std::cmp::PartialEq;
use std::iter::Iterator;
use std::ops::Index;
use std::option::Option::Some;
use std::result::Result;
use std::sync::atomic::Ordering;
use std::thread;
use std::vec::Vec;

impl BatchRunner<TestPayload> for TestRunner {
    fn collect(
        &self,
        _lane: &mut Lane,
        batch: ExecBatch<TestPayload>,
        result: Result<(), EventError>,
    ) {
        let ids = batch.tasks.iter().map(|t| t.id).collect();
        self.collects.lock().unwrap().push((ids, result));
        if self.panic_collect {
            panic!("collect failed");
        }
    }

    fn run(&self, lane: &mut Lane, batch: &mut ExecBatch<TestPayload>) -> Launch {
        let ids: Vec<u32> = batch.tasks.iter().map(|t| t.id).collect();
        self.runs
            .lock()
            .unwrap()
            .push(RunLog {
                kind: lane.kind(),
                ids: ids.clone(),
                spans: batch.spans.clone(),
                batches: batch.batches.clone(),
            });
        self.entered.fetch_add(1, Ordering::SeqCst);
        if self.panic_run {
            panic!("run failed");
        }
        if self.gated.contains(&ids[0]) {
            self.gate.wait();
        }
        if let Some((_, d)) = self.sleep.iter().find(|(k, _)| *k == lane.kind()) {
            thread::sleep(*d);
        }
        self.launch
    }
}
