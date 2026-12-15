use crate::b::inner_resource::InnerResource;
use crate::b::lifecycle_error::LifecycleError;
use crate::d::load_ticket::LoadTicket;
use crate::c::resource::Resource;
use crate::a::resource_loader::ResourceLoader;
use crate::a::resource_state::ResourceState;
use crate::a::deadline::deadline;
use crate::a::panic_payload_text::panic_payload_text;
use log::debug;
use log::error;
use log::warn;
use std::clone::Clone;
use std::cmp::PartialEq;
use std::marker::Send;
use std::marker::Sync;
use std::mem::drop;
use std::option::Option::None;
use std::option::Option::Some;
use std::option::Option;
use std::panic::AssertUnwindSafe;
use std::panic::catch_unwind;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::string::ToString;
use std::sync::Arc;
use std::time::Instant;
use crate::a::resource_state::ResourceState::Backoff;
use crate::a::resource_state::ResourceState::Loading;
use crate::a::resource_state::ResourceState::Ready;
use crate::b::lifecycle_error::LifecycleError::Failed;

impl<H: Send + Sync + 'static> LoadTicket<H> {
    /// Runs the loader synchronously on the caller's thread. A loader panic is
    /// treated as a load error.
    pub(crate) fn run(mut self, now: Instant) -> Result<(), LifecycleError> {
        let resource = Arc::clone(&self.resource);
        let outcome = match catch_unwind(AssertUnwindSafe(|| resource.loader.load())) {
            Ok(result) => result,
            Err(payload) => {
                Err(
                    format!(
                        "loader panicked: {}", panic_payload_text(&* payload)
                        .unwrap_or("unknown panic")
                    ),
                )
            }
        };
        self.armed = false;
        let mut discarded: Option<H> = None;
        let result = {
            let mut inner = resource.inner.lock();
            if inner.state != Loading || inner.epoch != self.epoch {
                warn!(
                    "resource {}: load result of task {} discarded, state changed meanwhile",
                    resource.key, self.task_id
                );
                Err(
                    match outcome {
                        Ok(handle) => {
                            discarded = Some(handle);
                            Failed(
                                "load superseded by a state change".to_string(),
                            )
                        }
                        Err(message) => Failed(message),
                    },
                )
            } else {
                match outcome {
                    Ok(handle) => {
                        inner.handle = Some(Arc::new(handle));
                        inner.state = Ready;
                        inner.backoff_until = None;
                        inner.last_used = Some(now);
                        Ok(())
                    }
                    Err(message) => {
                        inner.state = Backoff;
                        inner.backoff_until = Some(deadline(now, resource.backoff));
                        Err(Failed(message))
                    }
                }
            }
        };
        drop(discarded);
        match &result {
            Ok(()) => {
                debug!("resource {}: loaded by task {}", resource.key, self.task_id)
            }
            Err(Failed(message)) => {
                error!(
                    "resource {}: load failed (task {}): {}", resource.key, self.task_id,
                    message
                )
            }
            Err(_) => {}
        }
        result
    }
}
