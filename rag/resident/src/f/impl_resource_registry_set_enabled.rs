use crate::b::lifecycle_error::LifecycleError::UnknownResource;
use crate::b::inner_resource::InnerResource;
use crate::b::lifecycle_error::LifecycleError;
use crate::c::resource_struct::Resource;
use crate::d::resource_registry::ResourceRegistry;
use std::marker::Send;
use std::marker::Sync;
use std::result::Result::Ok;
use std::result::Result;
use std::string::ToString;

impl<H: Send + Sync + 'static> ResourceRegistry<H> {
    /// Enables or disables availability. Does not load or unload.
    pub(crate) fn set_enabled(&self, key: &str, enabled: bool) -> Result<(), LifecycleError> {
        let resource = self
            .find(key)
            .ok_or_else(|| UnknownResource(key.to_string()))?;
        resource.inner.lock().enabled = enabled;
        Ok(())
    }
}
