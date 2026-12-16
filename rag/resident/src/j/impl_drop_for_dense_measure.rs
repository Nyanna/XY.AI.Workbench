use std::sync::atomic::Ordering::Relaxed;
use crate::i::dense_measure::DenseMeasure;
use crate::h::gpu_workspace::GpuWorkspace;
use crate::b::region_handle::RegionHandle;
use std::clone::Clone;
use std::ops::Drop;

impl Drop for DenseMeasure {
    fn drop(&mut self) {
        if !self.in_flight.load(Relaxed) {
            self.workspace.release(self.region.clone());
        }
    }
}
