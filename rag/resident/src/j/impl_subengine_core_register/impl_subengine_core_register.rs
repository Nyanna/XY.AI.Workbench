use crate::c::capability_set::CapabilitySet;
use crate::a::device_handle::DeviceHandle;
use crate::a::device_kind::DeviceKind;
use crate::a::execution_environment::ExecutionEnvironment;
use crate::a::index_id::IndexId;
use crate::e::lane::Lane;
use crate::a::lane_kind::LaneKind;
use crate::a::model_id::ModelId;
use crate::a::queue_kind::QueueKind;
use crate::h::queue_registrations::QueueRegistrations;
use crate::g::registration::Registration;
use crate::a::resource_kind::ResourceKind;
use crate::e::resource_requirements::ResourceRequirements;
use crate::g::state_subengine::StateSubengine;
use crate::d::subengine_config::SubengineConfig;
use crate::i::subengine_core::SubengineCore;
use std::clone::Clone;
use std::option::Option::Some;
use std::option::Option;
use crate::a::execution_environment::ExecutionEnvironment::Any;
use crate::a::queue_kind::QueueKind::Shared;

impl SubengineCore {
    /// Registers one resource in every queue it is compatible with. Needs the state lock.
    pub(crate) fn register(
        &self,
        st: &StateSubengine,
        kind: ResourceKind,
        model: Option<&ModelId>,
        index: Option<&IndexId>,
    ) {
        if !self.cfg.offers.contains(&kind) {
            return;
        }
        let mut req = ResourceRequirements::new(kind, Any);
        if let Some(m) = model {
            req = req.with_model(m.clone());
        }
        if let Some(i) = index {
            req = req.with_index(i.clone());
        }
        let mut targets = vec![(self.cfg.own_queue, & self.cfg.own_capabilities)];
        if !self.cfg.shared_capabilities.is_empty() {
            targets.push((Shared, &self.cfg.shared_capabilities));
        }
        for (queue, caps) in targets {
            if req.is_satisfied_by(self.cfg.device.kind(), caps) {
                self.registrations
                    .upsert(Registration {
                        subengine: self.cfg.name.clone(),
                        queue,
                        kind,
                        model: model.cloned(),
                        index: index.cloned(),
                        capabilities: caps.clone(),
                        device: self.cfg.device,
                        lanes: st.lanes.clone(),
                    });
            }
        }
    }
}
