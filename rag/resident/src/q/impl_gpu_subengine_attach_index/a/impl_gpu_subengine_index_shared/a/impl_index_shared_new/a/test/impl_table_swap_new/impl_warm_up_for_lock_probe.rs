use crate::c::launch_key::LaunchKey;
use crate::h::launcher::Launcher;
use crate::q::impl_gpu_subengine_attach_index::a::impl_gpu_subengine_index_shared::a::impl_index_shared_new::a::impl_table_swap_new::tests::lock_probe::LockProbe;
use crate::d::warm_up::WarmUp;
use crate::a::lock::lock;
use std::clone::Clone;
use std::result::Result::Ok;
use std::result::Result;
use std::string::String;
use std::sync::atomic::Ordering;
use std::sync::atomic::Ordering::SeqCst;

impl WarmUp for LockProbe {
    fn warm_up(&self, key: &LaunchKey) -> Result<(), String> {
        let launcher = lock(&self.launcher).clone().unwrap();
        self.observed_warm.store(launcher.is_warm(key), SeqCst);
        self.reached.store(true, SeqCst);
        Ok(())
    }
}
