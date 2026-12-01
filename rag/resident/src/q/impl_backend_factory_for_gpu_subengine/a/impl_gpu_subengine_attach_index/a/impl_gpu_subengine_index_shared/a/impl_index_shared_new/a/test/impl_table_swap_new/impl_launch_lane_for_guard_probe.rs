#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_gpu_subengine_index_shared::a::impl_index_shared_new::a::impl_table_swap_new::tests::guard_probe::GuardProbe;
use crate::b::launch_args::LaunchArgs;
use crate::j::impl_launcher_launch::a::launch_lane::LaunchLane;
use crate::g::table_swap::TableSwap;
use crate::a::lock::lock;
use std::result::Result::Ok;
use std::result::Result;
use std::string::String;

impl LaunchLane<()> for GuardProbe {
    fn launch(&self, _item: &(), _args: &LaunchArgs) -> Result<(), String> {
        lock(&self.seen_min).push(self.swap.min_reader_epoch());
        Ok(())
    }
}
