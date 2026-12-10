#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::b::impl_transformer_model_load::a::to_lib_dtype::tests::dim_max::DIMMax;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::b::impl_transformer_model_load::a::to_lib_dtype::tests::fixture_max::FixtureMax;
use crate::a::lib_tensor::LibTensor;
use crate::b::ram_source::RamSource;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::b::impl_transformer_model_load::a::to_lib_dtype::tests::seg_max::SEGMax;
use crate::a::segment_id::SegmentId;
use crate::a::shape_error::ShapeError;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::b::impl_transformer_model_load::a::to_lib_dtype::tests::val::val;
use candle_core::Device;
use candle_core::Tensor;
use std::iter::Iterator;
use std::ops::Add;
use std::option::Option::Some;
use std::vec::Vec;

pub(crate) fn fixtureMax(tokens: &[usize]) -> FixtureMax {
    let mut counter = 0;
    let slots: Vec<Vec<f32>> = tokens
        .iter()
        .map(|&t| {
            (0..t * DIMMax)
                .map(|_| {
                    counter += 1;
                    val(counter)
                })
                .collect()
        })
        .collect();
    let mut src = RamSource::new(DIMMax as u32).unwrap();
    src.insert_segment(SEGMax, slots.iter().cloned().map(Some).collect()).unwrap();
    let mut offsets = vec![0u64];
    for s in &slots {
        offsets.push(offsets.last().unwrap() + s.len() as u64 * 4);
    }
    let flat: Vec<f32> = slots.iter().flatten().copied().collect();
    let rows = flat.len() / DIMMax;
    let t = Tensor::from_vec(flat, (rows, DIMMax), &Device::Cpu).unwrap();
    FixtureMax {
        src,
        slots,
        offsets,
        tensor: LibTensor::from_lib(t),
    }
}
