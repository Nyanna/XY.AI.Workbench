use crate::c::claim_queue::ClaimQueue;
use crate::d::lease_resource::LeaseResource;
#[cfg(test)]
use crate::i::worker_loop::tests::no_exec::NoExec;
use crate::h::op_meta::OpMeta;
use crate::e::resource_exec::ResourceExec;

impl ResourceExec for NoExec {
    type Entry = ClaimQueue<OpMeta, (), (), ()>;

    fn execute(
        &self,
        _entry: Self::Entry,
        _lease: crate::d::lease_resource::LeaseResource<
            Self,
        >,
    ) {}

    fn has_capacity(&self) -> bool {
        false
    }
}
