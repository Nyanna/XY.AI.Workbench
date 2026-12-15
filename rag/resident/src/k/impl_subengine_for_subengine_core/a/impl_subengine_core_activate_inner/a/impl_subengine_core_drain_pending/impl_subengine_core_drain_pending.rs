use crate::a::resource_kind::ResourceKind;
use crate::e::resource_requirements::ResourceRequirements;
use crate::g::state_subengine::StateSubengine;
use crate::d::subengine_config::SubengineConfig;
use crate::i::subengine_core::SubengineCore;
use crate::a::lock::lock;
use log::debug;
use std::mem::take;

impl SubengineCore {
    /// Announced requirements are consumed by an activation; nothing is loaded for them.
    pub(crate) fn drain_pending(&self) {
        let mut st = lock(&self.state);
        for req in take(&mut st.pending) {
            if !Self::is_owned(&st, &req) {
                debug!(
                    "{}: no owned resource for announced {:?}", self.cfg.name, req.kind()
                );
            }
        }
    }
}
