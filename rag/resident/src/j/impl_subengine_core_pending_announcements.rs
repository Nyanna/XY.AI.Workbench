use crate::e::resource_requirements::ResourceRequirements;
use crate::g::state_subengine::StateSubengine;
use crate::i::subengine_core::SubengineCore;
use crate::a::lock::lock;
use std::clone::Clone;
use std::vec::Vec;

impl SubengineCore {
    /// Requirements announced since the last `activate`, deduplicated, in announcement order.
    pub(crate) fn pending_announcements(&self) -> Vec<ResourceRequirements> {
        lock(&self.state).pending.clone()
    }
}
