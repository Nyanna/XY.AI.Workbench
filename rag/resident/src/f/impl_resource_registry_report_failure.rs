use crate::b::inner_resource::InnerResource;
use crate::a::lifecycle_config::LifecycleConfig;
use crate::b::lifecycle_error::LifecycleError;
use crate::c::resource::Resource;
use crate::d::resource_registry::ResourceRegistry;
use crate::a::resource_state::ResourceState;
use crate::a::deadline::deadline;
use log::error;
use std::marker::Send;
use std::marker::Sync;
use std::mem::drop;
use std::option::Option::Some;
use std::result::Result::Ok;
use std::result::Result;
use std::string::ToString;
use std::time::Instant;
use crate::a::resource_state::ResourceState::Backoff;
use crate::b::lifecycle_error::LifecycleError::UnknownResource;

impl<H: Send + Sync + 'static> ResourceRegistry<H> {
    /// Start error of an operation on a loaded resource: any state -> Backoff.
    /// Drops the registry's handle; existing leases stay valid.
    pub(crate) fn report_failure(
        &self,
        key: &str,
        task_id: u64,
        reason: &str,
        now: Instant,
    ) -> Result<(), LifecycleError> {
        let resource = self
            .find(key)
            .ok_or_else(|| UnknownResource(key.to_string()))?;
        let dropped = {
            let mut inner = resource.inner.lock();
            inner.state = Backoff;
            inner.backoff_until = Some(deadline(now, self.config.backoff));
            inner.epoch += 1;
            inner.handle.take()
        };
        drop(dropped);
        error!("resource {key}: failure reported by task {task_id}: {reason}");
        Ok(())
    }
}
