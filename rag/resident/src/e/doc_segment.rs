use crate::a::lib_tensor::LibTensor;
use crate::d::segment_desc::SegmentDesc;

pub(crate) struct DocSegment<'a> {
    pub(crate) desc: SegmentDesc,
    pub(crate) offsets: &'a [u64],
    pub(crate) tokens: &'a LibTensor,
}
