use crate::e::lane::Lane;
use crate::a::lane_kind::LaneKind;
use crate::g::state_subengine::StateSubengine;
use crate::i::subengine_core::SubengineCore;
use crate::b::subengine_error::SubengineError;
use crate::a::lock::lock;
use std::clone::Clone;
use std::cmp::PartialEq;
use std::convert::AsRef;
use std::iter::Iterator;
use std::ops::FnOnce;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::sync::Arc;
use crate::b::subengine_error::SubengineError::NotActive;
use crate::b::subengine_error::SubengineError::UnknownLane;

impl SubengineCore {
    /// Runs `f` with exclusive access to the lane of that kind.
    pub(crate) fn with_lane<T>(
        &self,
        kind: LaneKind,
        f: impl FnOnce(&mut Lane) -> T,
    ) -> Result<T, SubengineError> {
        let lane = {
            let st = lock(&self.state);
            if !st.active {
                return Err(NotActive);
            }
            st.lanes.iter().find(|(k, _)| *k == kind).map(|(_, l)| Arc::clone(l))
        }
            .ok_or(UnknownLane(kind))?;
        let mut guard = lock(lane.as_ref());
        Ok(f(&mut guard))
    }
}
