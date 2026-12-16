use crate::c::capability_set::CapabilitySet;
use crate::a::device_handle::DeviceHandle;
use crate::a::device_kind::DeviceKind;
use crate::e::kernel_provider::KernelProvider;
use crate::b::lane_config::LaneConfig;
use crate::f::lane_factory::LaneFactory;
use crate::a::lane_kind::LaneKind;
use crate::a::name::Name;
use crate::f::path_policy::PathPolicy;
use crate::a::queue_kind::QueueKind;
use crate::h::queue_registrations::QueueRegistrations;
use crate::a::resource_kind::ResourceKind;
use crate::g::state_subengine::StateSubengine;
use crate::d::subengine_config::SubengineConfig;
use crate::i::subengine_core::SubengineCore;
use crate::b::subengine_error::SubengineError;
use crate::c::batch_size_capability::batch_sizeCapability;
use crate::j::impl_subengine_core_new::a::cpu_reference::cpu_reference;
use crate::j::impl_subengine_core_new::a::gpu_reference::gpu_reference;
use crate::c::thread_count::thread_count;
use crate::c::tile_size::tile_size;
use std::cmp::PartialEq;
use std::default::Default;
use std::iter::Iterator;
use std::ops::Fn;
use std::ops::Index;
use std::option::Option::Some;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::string::String;
use std::string::ToString;
use std::sync::Arc;
use std::sync::Mutex;
use std::vec::Vec;

impl SubengineCore {
    /// Validates only; creates no lane and starts nothing.
    pub(crate) fn new(
        mut cfg: SubengineConfig,
        lanes: Arc<dyn LaneFactory>,
        policy: Arc<dyn PathPolicy>,
        kernels: Arc<dyn KernelProvider>,
        registrations: Arc<QueueRegistrations>,
    ) -> Result<Self, SubengineError> {
        let invalid = |text: String| -> Result<Self, SubengineError> {
            Err(SubengineError::InvalidConfig(text))
        };
        let (expected_queue, reference) = match cfg.device.kind() {
            DeviceKind::Cpu => (QueueKind::Cpu, cpu_reference()),
            DeviceKind::Gpu => (QueueKind::Gpu, gpu_reference()),
        };
        if cfg.own_queue != expected_queue {
            return invalid(
                format!(
                    "own queue {:?} does not match device {}", cfg.own_queue, cfg.device
                ),
            );
        }
        if !cfg.shared_capabilities.is_within(&cfg.own_capabilities) {
            return invalid(
                "shared capabilities exceed the own capabilities".to_string(),
            );
        }
        if !within_reference(&cfg.own_capabilities, &reference) {
            return invalid(
                format!("own capabilities exceed the reference of device {}", cfg.device),
            );
        }
        if let Some(l) = cfg.lanes.iter().find(|l| l.device != cfg.device) {
            return invalid(
                format!(
                    "lane {:?} is configured for device {}, expected {}", l.kind, l
                    .device, cfg.device
                ),
            );
        }
        for (i, l) in cfg.lanes.iter().enumerate() {
            if cfg.lanes[..i].iter().any(|p| p.kind == l.kind) {
                return invalid(format!("lane kind {:?} is configured twice", l.kind));
            }
        }
        if cfg.name.is_empty() {
            return invalid("name is empty".to_string());
        }
        let mut offers = Vec::with_capacity(cfg.offers.len());
        for kind in cfg.offers.drain(..) {
            if !offers.contains(&kind) {
                offers.push(kind);
            }
        }
        cfg.offers = offers;
        Ok(Self {
            cfg,
            lane_factory: lanes,
            policy,
            kernels,
            registrations,
            activation: Mutex::new(()),
            state: Mutex::new(StateSubengine::default()),
        })
    }
}

/// Numeric tuning axes have no fixed value set, so the reference does not bound them.
pub(crate) fn within_reference(own: &CapabilitySet, reference: &CapabilitySet) -> bool {
    let tuning = [crate::c::batch_size_capability::batch_sizeCapability(), crate::c::tile_size::tile_size(), crate::c::thread_count::thread_count()];
    own.iter()
        .all(|(axis, value)| tuning.contains(axis) || reference.contains(axis, value))
}
