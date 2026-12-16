use crate::a::device_handle::DeviceHandle;
use crate::a::device_kind::DeviceKind;
use crate::a::index_id::IndexId;
use crate::c::index_segment::IndexSegment;
use crate::e::lane::Lane;
use crate::b::lane_config::LaneConfig;
use crate::f::lane_factory::LaneFactory;
use crate::a::lane_kind::LaneKind;
use crate::d::loaded_encoder::LoadedEncoder;
use crate::a::model_id::ModelId;
use crate::a::resource_kind::ResourceKind;
use crate::f::shared_lane::SharedLane;
use crate::g::state_subengine::StateSubengine;
use crate::d::subengine_config::SubengineConfig;
use crate::i::subengine_core::SubengineCore;
use crate::b::subengine_error::SubengineError;
use crate::a::lock::lock;
use std::cmp::PartialEq;
use std::option::Option::None;
use std::option::Option::Some;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::sync::Arc;
use std::sync::Mutex;
use std::vec::Vec;

impl SubengineCore {
    pub(crate) fn activate_inner(&self) -> Result<(), SubengineError> {
        let _serial = lock(&self.activation);
        if lock(&self.state).active {
            self.drain_pending();
            return Ok(());
        }
        let gpu = self.cfg.device.kind() == DeviceKind::Gpu;
        let mut lanes: Vec<(LaneKind, SharedLane)> = Vec::with_capacity(
            self.cfg.lanes.len(),
        );
        for cfg in &self.cfg.lanes {
            let lane = self
                .lane_factory
                .create(cfg)
                .map_err(|reason| SubengineError::LaneCreation {
                    kind: cfg.kind,
                    reason,
                })?;
            if lane.kind() != cfg.kind || lane.device() != cfg.device {
                return Err(SubengineError::LaneCreation {
                    kind: cfg.kind,
                    reason: format!(
                        "factory returned lane {:?} on {} instead", lane.kind(), lane
                        .device()
                    ),
                });
            }
            if gpu && lane.stream().is_none() {
                return Err(SubengineError::LaneWithoutStream {
                    kind: cfg.kind,
                });
            }
            lanes.push((cfg.kind, Arc::new(Mutex::new(lane))));
        }
        {
            let mut st = lock(&self.state);
            st.lanes = lanes;
            st.active = true;
            for (model, _) in &st.encoders {
                self.register(&st, ResourceKind::Encoder, Some(model), None);
            }
            if st.scorer {
                self.register(&st, ResourceKind::Scorer, None, None);
            }
            for seg in &st.segments {
                self.register(&st, ResourceKind::Index, None, Some(&seg.index));
            }
        }
        self.drain_pending();
        Ok(())
    }
}
