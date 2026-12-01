#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_gpu_subengine_index_shared::a::impl_index_shared_new::a::impl_table_swap_new::tests::first_call::FirstCall;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_gpu_subengine_index_shared::a::impl_index_shared_new::a::impl_table_swap_new::tests::gated_warm_up::GatedWarmUp;
use crate::c::launch_key::LaunchKey;
use crate::d::warm_up::WarmUp;
use crate::a::lock::lock;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::string::String;
use std::string::ToString;
use std::sync::atomic::Ordering;

impl WarmUp for GatedWarmUp {
    fn warm_up(&self, _key: &LaunchKey) -> Result<(), String> {
        if self.calls.fetch_add(1, Ordering::SeqCst) > 0 {
            return Ok(());
        }
        lock(&self.entered).send(()).unwrap();
        lock(&self.gate).recv().unwrap();
        match self.first {
            FirstCall::Succeed => Ok(()),
            FirstCall::Fail => Err("gated boom".to_string()),
            FirstCall::Panic => panic!("warm-up panic"),
        }
    }
}
