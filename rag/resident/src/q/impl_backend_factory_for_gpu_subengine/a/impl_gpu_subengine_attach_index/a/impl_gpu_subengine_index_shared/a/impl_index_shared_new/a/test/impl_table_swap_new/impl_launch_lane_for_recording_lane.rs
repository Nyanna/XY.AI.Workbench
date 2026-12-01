use crate::b::launch_args::LaunchArgs;
use crate::j::impl_launcher_launch::a::launch_lane::LaunchLane;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_gpu_subengine_index_shared::a::impl_index_shared_new::a::impl_table_swap_new::tests::recording_lane::RecordingLane;
use crate::a::lock::lock;
use std::clone::Clone;
use std::option::Option::None;
use std::option::Option::Some;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::string::String;
use std::vec::Vec;

impl LaunchLane<Vec<u8>> for RecordingLane {
    fn launch(&self, item: &Vec<u8>, args: &LaunchArgs) -> Result<(), String> {
        lock(&self.calls).push((item as *const Vec<u8> as usize, *args));
        match &self.fail {
            Some(text) => Err(text.clone()),
            None => Ok(()),
        }
    }
}
