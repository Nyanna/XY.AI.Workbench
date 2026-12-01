use crate::c::claim_queue::ClaimQueue;
use crate::f::has_resource_requirements::HasResourceRequirements;
use crate::d::queue::Queue;
use crate::e::resource_exec::ResourceExec;
use crate::a::resource_key_type::ResourceKey;
use crate::e::resource_requirements::ResourceRequirements;
use crate::g::subengine_loop::SubengineLoop;
use std::clone::Clone;
use std::collections::HashSet;
use std::marker::Send;
use std::marker::Sync;
use std::mem::drop;
use std::ops::Fn;
use std::option::Option::Some;
use std::vec::Vec;

impl<M, P, H> SubengineLoop<M, P, H>
where
    M: HasResourceRequirements + Send + Sync + 'static,
    P: Send + 'static,
    H: ResourceExec<Entry = ClaimQueue<M, P, (), ()>>, {
    pub(crate) fn survey(&self, queue: &Queue<M, P, (), ()>) -> Vec<ResourceKey> {
        let mut seen: HashSet<ResourceKey> = HashSet::new();
        let mut keys: Vec<ResourceKey> = Vec::new();
        let none = queue.take_where(|meta| {
            if (self.filter)(meta) {
                if let Some(key) = (self.resolver)(meta.resource_requirements()) {
                    if seen.insert(key.clone()) {
                        keys.push(key);
                    }
                }
            }
            false
        });
        drop(none);
        keys
    }
}
