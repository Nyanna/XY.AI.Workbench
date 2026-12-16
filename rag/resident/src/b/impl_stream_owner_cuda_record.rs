use cudarc::driver::result::event::record as event_record;
use crate::a::cu_event_cuda::CuEventCuda;
use crate::a::stream_owner_cuda::StreamOwnerCuda;
use crate::a::text_cuda::textCuda;
use cudarc::driver::result::event::create;
use cudarc::driver::result;
use cudarc::driver::sys::CUevent_flags_enum as CUevent_flags;
use cudarc::driver::sys;
use std::clone::Clone;
use std::result::Result::Ok;
use std::result::Result;
use std::string::String;
use std::sync::Arc;

impl StreamOwnerCuda {
    pub(crate) fn record(self: &Arc<Self>) -> Result<CuEventCuda, String> {
        self.ctx.bind_to_thread().map_err(textCuda)?;
        let raw = create(CUevent_flags::CU_EVENT_DISABLE_TIMING)
            .map_err(textCuda)?;
        let event = CuEventCuda {
            ctx: Arc::clone(&self.ctx),
            raw,
        };
        unsafe { event_record(event.raw, self.raw) }.map_err(textCuda)?;
        Ok(event)
    }
}
