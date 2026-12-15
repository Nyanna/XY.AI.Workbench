use crate::b::batch_meta::BatchMeta;
use crate::b::batch_payload::BatchPayload;
use crate::h::gpu_lane_resource::GpuLaneResource;
use crate::f::has_resource_requirements::HasResourceRequirements;
use crate::e::lane::Lane;
use crate::f::lane_slot::LaneSlot;
use crate::b::load_meter::LoadMeter;
use std::iter::Iterator;
use std::marker::Send;
use std::marker::Sync;
use std::ops::Index;
use std::option::Option::Some;
use std::sync::atomic::Ordering;
use std::vec::Vec;
use std::sync::atomic::Ordering::SeqCst;

impl<M, P> GpuLaneResource<M, P>
where
    P: BatchPayload,
    M: BatchMeta + HasResourceRequirements + Send + Sync + 'static, {
    pub(crate) fn acquire_lane(&self) -> (usize, Lane) {
        let throughputs: Vec<f64> = self
            .slots
            .iter()
            .map(|s| s.meter.throughput())
            .collect();
        let mut idle: Vec<usize> = (0..self.slots.len())
            .filter(|&i| !self.slots[i].busy.load(SeqCst))
            .collect();
        idle.sort_by(|&a, &b| throughputs[b].total_cmp(&throughputs[a]));
        for i in idle {
            if let Some(lane) = self.slots[i].try_take() {
                return (i, lane);
            }
        }
        let mut best = 0;
        for i in 1..throughputs.len() {
            if throughputs[i].total_cmp(&throughputs[best]).is_gt() {
                best = i;
            }
        }
        (best, self.slots[best].take_blocking())
    }
}
