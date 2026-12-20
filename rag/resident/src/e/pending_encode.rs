use crate::d::lease_resource::LeaseResource;
use crate::a::lib_tensor::LibTensor;
use crate::d::loaded_encoder::LoadedEncoder;
use std::vec::Vec;
use std::ops::Drop;
use std::time::Instant;
use std::option::Option;
use std::result::Result;
use std::string::String;
use std::sync::OnceLock;
/// Device results of a launched Embedding batch, kept until its lane event completed.
pub(crate) struct PendingEncode {
    /// Pooled rows of every token batch with the batch's row positions.
    pub(crate) groups: Vec<(Vec<u32>, LibTensor)>,
    /// Keeps the encoder resident while its results are in flight.
    pub(crate) leases: Vec<LeaseResource<LoadedEncoder>>,
    pub(crate) _copy_source: Option<LibTensor>,
    pub(crate) total: usize,
    pub(crate) host_rows: OnceLock<Result<Vec<Option<Vec<f32>>>, String>>,
}
impl Drop for PendingEncode {
    fn drop(&mut self) {
        for lease in self.leases.drain(..) {
            lease.release(Instant::now());
        }
    }
}
