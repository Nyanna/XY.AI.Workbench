use crate::a::index_id::IndexId;
use crate::c::index_segment::IndexSegment;
use crate::a::model_id::ModelId;
use crate::b::region_handle::RegionHandle;
use crate::a::resource_kind::ResourceKind;
use crate::g::state_subengine::StateSubengine;
use crate::i::subengine_core::SubengineCore;
use crate::b::subengine_error::SubengineError;
use crate::a::lock::lock;
use std::clone::Clone;
use std::cmp::PartialEq;
use std::iter::Iterator;
use std::option::Option::None;
use std::option::Option::Some;
use std::result::Result::Ok;
use std::result::Result;
use crate::a::resource_kind::ResourceKind::Index;

impl SubengineCore {
    /// Segments are identified by index and region; adopting one again replaces it.
    pub(crate) fn adopt_index_segment(&self, seg: IndexSegment) -> Result<(), SubengineError> {
        self.require_offer(Index)?;
        let mut st = lock(&self.state);
        let index = seg.index.clone();
        match st
            .segments
            .iter_mut()
            .find(|s| s.index == seg.index && s.region == seg.region)
        {
            Some(slot) => *slot = seg,
            None => st.segments.push(seg),
        }
        if st.active {
            self.register(&st, Index, None, Some(&index));
        }
        Ok(())
    }
}
