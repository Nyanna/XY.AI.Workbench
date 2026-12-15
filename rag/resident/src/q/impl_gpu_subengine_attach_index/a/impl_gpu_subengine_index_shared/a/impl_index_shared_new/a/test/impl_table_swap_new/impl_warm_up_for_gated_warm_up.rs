use crate::q::impl_gpu_subengine_attach_index::a::impl_gpu_subengine_index_shared::a::impl_index_shared_new::a::impl_table_swap_new::tests::first_call::FirstCall;
use crate::q::impl_gpu_subengine_attach_index::a::impl_gpu_subengine_index_shared::a::impl_index_shared_new::a::impl_table_swap_new::tests::gated_warm_up::GatedWarmUp;
use crate::c::launch_key::LaunchKey;
use crate::d::warm_up::WarmUp;
use crate::a::lock::lock;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::string::String;
use std::string::ToString;
use std::sync::atomic::Ordering;
use crate::q::impl_gpu_subengine_attach_index::a::impl_gpu_subengine_index_shared::a::impl_index_shared_new::a::impl_table_swap_new::tests::first_call::FirstCall::Fail;
use crate::q::impl_gpu_subengine_attach_index::a::impl_gpu_subengine_index_shared::a::impl_index_shared_new::a::impl_table_swap_new::tests::first_call::FirstCall::Panic;
use crate::q::impl_gpu_subengine_attach_index::a::impl_gpu_subengine_index_shared::a::impl_index_shared_new::a::impl_table_swap_new::tests::first_call::FirstCall::Succeed;
use std::sync::atomic::Ordering::SeqCst;

impl WarmUp for GatedWarmUp {
    fn warm_up(&self, _key: &LaunchKey) -> Result<(), String> {
        if self.calls.fetch_add(1, SeqCst) > 0 {
            return Ok(());
        }
        lock(&self.entered).send(()).unwrap();
        lock(&self.gate).recv().unwrap();
        match self.first {
            Succeed => Ok(()),
            Fail => Err("gated boom".to_string()),
            Panic => panic!("warm-up panic"),
        }
    }
}
