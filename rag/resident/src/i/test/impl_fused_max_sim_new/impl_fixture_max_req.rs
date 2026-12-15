use crate::i::impl_fused_max_sim_new::tests::dim_max::DIMMax;
use crate::e::doc_segment::DocSegment;
use crate::i::impl_fused_max_sim_new::tests::fixture_max::FixtureMax;
use crate::a::lib_tensor::LibTensor;
use crate::b::ram_source::RamSource;
use crate::i::impl_fused_max_sim_new::tests::seg_max::SEGMax;
use crate::d::segment_desc::SegmentDesc;
use crate::a::segment_id::SegmentId;
use crate::f::top_k_request::TopKRequest;
use std::ops::Range;

impl FixtureMax {
    pub(crate) fn req<'a>(
        &'a self,
        desc: SegmentDesc,
        range: Range<u32>,
        queries: &'a [&'a [f32]],
        k: usize,
    ) -> TopKRequest<'a> {
        TopKRequest {
            src: &self.src,
            segment: SEGMax,
            docs: DocSegment {
                desc,
                offsets: &self.offsets,
                tokens: &self.tensor,
            },
            range,
            queries,
            dim: DIMMax,
            k,
        }
    }
}
