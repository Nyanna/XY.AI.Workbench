use crate::c::claim_queue::ClaimQueue;
use crate::f::has_resource_requirements::HasResourceRequirements;
use crate::e::resource_exec::ResourceExec;
use crate::e::resource_requirements::ResourceRequirements;
use crate::g::subengine_loop::SubengineLoop;
use std::cmp::PartialEq;
use std::marker::Send;
use std::marker::Sync;
use std::ops::Fn;
use std::option::Option::Some;

impl<M, P, H> SubengineLoop<M, P, H>
where
    M: HasResourceRequirements + Send + Sync + 'static,
    P: Send + 'static,
    H: ResourceExec<Entry = ClaimQueue<M, P, (), ()>>, {
    pub(crate) fn matches(&self, meta: &M, key: &str) -> bool {
        (self.filter)(meta)
            && (self.resolver)(meta.resource_requirements()).as_deref() == Some(key)
    }
}
