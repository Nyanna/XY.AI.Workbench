use crate::b::batch_meta::BatchMeta;
use crate::b::batch_payload::BatchPayload;
use crate::f::has_resource_requirements::HasResourceRequirements;
use crate::h::in_flight::InFlight;
use crate::h::lane_resource::GpuLaneResource;
use crate::a::lock::lock;
use std::marker::Send;
use std::marker::Sync;
use std::ops::DerefMut;

impl<M, P> GpuLaneResource<M, P>
where
    P: BatchPayload,
    M: BatchMeta + HasResourceRequirements + Send + Sync + 'static, {
    /// Drops all batches in flight: claims become `Abandoned`, leases are released. Lanes stay
    /// with `GpuCompletion`. Only valid once the device no longer reads the batch data
    /// (shutdown after stream synchronisation). Returns the number of dropped batches.
    pub(crate) fn abort_in_flight(&self) -> usize {
        let records = std::mem::take(&mut *lock(&self.in_flight));
        records.len()
    }
}
