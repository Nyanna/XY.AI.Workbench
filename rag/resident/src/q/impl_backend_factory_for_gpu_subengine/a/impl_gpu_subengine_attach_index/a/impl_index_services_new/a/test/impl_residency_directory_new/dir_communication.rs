use crate::f::segment_binding::SegmentBinding;
use crate::a::segment_id::SegmentId;
use std::collections::HashMap;
use std::default::Default;

#[derive(Default)]
pub(crate) struct DirCommunication(pub(crate) HashMap<SegmentId, SegmentBinding>);
