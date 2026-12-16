use crate::i::dense_measure::DenseMeasure;
use crate::h::gpu_workspace::GpuWorkspace;
use crate::b::region_handle::RegionHandle;
use std::clone::Clone;
use std::ops::Drop;
use std::sync::atomic::Ordering;

impl Drop for DenseMeasure {
    fn drop(&mut self) {
        if !self.in_flight.load(Ordering::Relaxed) {
            self.workspace.release(self.region.clone());
        }
    }
}
