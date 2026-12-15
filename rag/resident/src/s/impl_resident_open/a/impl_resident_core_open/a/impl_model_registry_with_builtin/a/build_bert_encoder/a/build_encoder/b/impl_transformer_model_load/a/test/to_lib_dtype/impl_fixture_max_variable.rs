use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::b::impl_transformer_model_load::a::to_lib_dtype::tests::fixture_max::FixtureMax;
use crate::b::region_handle::RegionHandle;
use crate::d::segment_desc::SegmentDesc;
use crate::c::segment_layout::SegmentLayout;
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::b::impl_transformer_model_load::a::to_lib_dtype::tests::region_max::regionMax;
use crate::c::segment_layout::SegmentLayout::Variable;

impl FixtureMax {
    pub(crate) fn variable(&self) -> SegmentDesc {
        SegmentDesc {
            base: 0,
            entries: self.slots.len() as u64,
            layout: Variable {
                offsets: regionMax(9, 64),
            },
        }
    }
}
