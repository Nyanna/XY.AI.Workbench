use crate::a::entry_id::EntryId;
use crate::k::gpu_services::GpuServices;
use crate::l::inner_state::InnerState;
use crate::j::state_state::StateState;
use crate::c::update::Update;
use crate::a::update_kind::UpdateKind;
use crate::d::update_queue::UpdateQueue;
use crate::a::lock::lock;
use std::cmp::PartialEq;
use std::option::Option::Some;

impl InnerState {
    /// Resident entries are not checked here; in flight or a pending Bind is.
    pub(crate) fn is_waiting(&self, id: EntryId) -> bool {
        let binding = matches!(
            self.services.updates().get(id), Some(u) if u.kind == UpdateKind::Bind
        );
        binding || lock(&self.state).in_flight.contains(&id)
    }
}
