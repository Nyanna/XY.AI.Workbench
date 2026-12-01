use crate::a::entry_id::EntryId;
use crate::k::gpu_services::GpuServices;
use crate::l::inner_state::InnerState;
use crate::d::residency_directory::ResidencyDirectory;
use crate::c::resident_reconcile::ResidentReconcile;
use crate::j::state_state::StateState;
use crate::c::update::Update;
use crate::a::update_kind::UpdateKind;
use crate::d::update_queue::UpdateQueue;
use crate::a::lock::lock;
use std::cmp::PartialEq;
use std::iter::Iterator;
use std::option::Option::Some;
use std::vec::Vec;

impl InnerState {
    /// Splits `ids` into entries that are present (resident, in flight or waiting for their
    /// bind) and missing ones. Both lists keep the input order.
    pub(crate) fn classify(
        &self,
        ids: impl Iterator<Item = EntryId>,
    ) -> (Vec<EntryId>, Vec<EntryId>) {
        let directory = lock(self.services.residency());
        let state = lock(&self.state);
        let updates = self.services.updates();
        let mut present = Vec::new();
        let mut missing = Vec::new();
        for id in ids {
            let binding = matches!(
                updates.get(id), Some(u) if u.kind == UpdateKind::Bind
            );
            if directory.get(id).is_some() || state.in_flight.contains(&id) || binding {
                present.push(id);
            } else {
                missing.push(id);
            }
        }
        (present, missing)
    }
}
