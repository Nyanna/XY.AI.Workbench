use crate::c::cpu_error::CpuError;
use crate::e::init_request::InitRequest;
use crate::d::lease_resource::LeaseResource;
use crate::b::lifecycle_error::LifecycleError;
use crate::d::load_ticket::LoadTicket;
use crate::d::resource_registry::ResourceRegistry;
use std::marker::Send;
use std::marker::Sync;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::string::ToString;
use std::time::Duration;
use std::time::Instant;
use crate::b::lifecycle_error::LifecycleError::Failed;
use crate::c::cpu_error::CpuError::Load;
use crate::e::init_request::InitRequest::Loading;
use crate::e::init_request::InitRequest::Ready;
use crate::e::init_request::InitRequest::Started;
use std::thread::sleep;

pub(crate) fn acquire<H: Send + Sync + 'static>(
    registry: &ResourceRegistry<H>,
    key: &str,
) -> Result<LeaseResource<H>, CpuError> {
    loop {
        match registry.request_init(key, 0, Instant::now()) {
            Ready(lease) => return Ok(lease),
            Started(ticket) => {
                ticket.run(Instant::now()).map_err(load_errorCpu)?
            }
            Loading => sleep(LOADING_POLL),
            InitRequest::Backoff { until } => return Err(CpuError::Backoff { until }),
            InitRequest::Unavailable => {
                return Err(CpuError::Unavailable(key.to_string()));
            }
        }
    }
}

pub(crate) const LOADING_POLL: Duration = Duration::from_millis(1);

pub(crate) fn load_errorCpu(error: LifecycleError) -> CpuError {
    match error {
        Failed(message) => Load(message),
        other => Load(format!("{other:?}")),
    }
}
