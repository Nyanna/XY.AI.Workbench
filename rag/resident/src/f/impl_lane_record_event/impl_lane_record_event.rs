use crate::a::device_handle::DeviceHandle;
use crate::d::event::Event;
use crate::b::event_error::EventError;
use crate::e::lane::Lane;
use crate::b::lane_config::LaneConfig;
use crate::c::lane_error::LaneError;
use crate::b::stream_backend::StreamBackend;
use crate::a::lock::lock;
use std::clone::Clone;
use std::ops::DerefMut;
use std::option::Option::Some;
use std::result::Result::Ok;
use std::result::Result;
use crate::c::lane_error::LaneError::NoStreamBackend;
use crate::c::lane_error::LaneError::Record;

impl Lane {
    pub(crate) fn record_event(&self) -> Result<Event, LaneError> {
        let stream = self.stream.as_deref().ok_or(NoStreamBackend)?;
        let backend = stream
            .record_event()
            .map_err(|cause| {
                Record(EventError {
                    device: self.cfg.device,
                    cause,
                })
            })?;
        let event = Event::gpu(self.cfg.device.ordinal().unwrap_or(0), backend);
        *lock(&self.last_event) = Some(event.clone());
        Ok(event)
    }
}
