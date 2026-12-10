use crate::c::claim_queue::ClaimQueue;
use crate::d::lease_resource::LeaseResource;
use crate::e::resource_exec::ResourceExec;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_subengine_loop_new::tests::test_handle::TestHandle;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_subengine_loop_new::tests::test_meta_subengine::TestMetaSubengine;
use std::mem::drop;
use std::result::Result::Ok;
use std::sync::atomic::Ordering;

impl ResourceExec for TestHandle {
    type Entry = ClaimQueue<TestMetaSubengine, u32, (), ()>;

    fn execute(&self, mut entry: Self::Entry, lease: LeaseResource<Self>) {
        self.remaining.fetch_sub(1, Ordering::SeqCst);
        let payload = entry.take_payload().unwrap();
        self.log.lock().push(payload);
        entry.complete(Ok(()));
        drop(lease);
    }

    fn has_capacity(&self) -> bool {
        self.remaining.load(Ordering::SeqCst) > 0
    }
}
