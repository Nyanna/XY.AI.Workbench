#[cfg(test)]
use crate::n::impl_gpu_manager_ensure::c::load_aggregated::load_aggregated::tests::fake_index_load::FakeIndexLoad;
use std::cmp::PartialOrd;
use std::ops::Add;
use std::ops::DerefMut;
use std::option::Option::Some;
use std::sync::atomic::Ordering;
use std::time::Duration;
use std::time::Instant;

impl FakeIndexLoad {
    pub(crate) fn meet(&self) {
        let Some(counter) = &self.rendezvous else {
            return;
        };
        counter.fetch_add(1, Ordering::SeqCst);
        let deadline = Instant::now() + Duration::from_secs(5);
        while counter.load(Ordering::SeqCst) < 2 {
            if Instant::now() > deadline {
                return;
            }
            std::thread::yield_now();
        }
        *self.met.lock().unwrap() = true;
    }
}
