use crate::a::access_error::AccessError;
use crate::c::access_region::AccessRegion;
use crate::k::cpu_context::CpuContext;
use crate::c::cpu_error::CpuError;
use crate::a::d_type_d::DTypeD;
use crate::c::encoder::Encoder;
use crate::d::lease_resource::LeaseResource;
use crate::d::loaded_encoder::LoadedEncoder;
use crate::c::loaded_tokenizer::LoadedTokenizer;
use crate::a::model_id::ModelId;
use crate::d::tensor_ref::TensorRef;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::tensor_cpu::tensorCpu;
use half::f16;
use std::convert::AsRef;
use std::convert::From;
use std::iter::Iterator;
use std::time::Instant;
use std::vec::Vec;

pub(crate) fn embed(ctx: &CpuContext<'_>, model: &ModelId, texts: &[&str]) -> Vec<Vec<f32>> {
    let tokens = ctx.tokenizer(model).unwrap();
    let encodings: Vec<_> = texts
        .iter()
        .map(|t| {
            let text = ctx.preprocess(model, t).unwrap();
            tokens.handle().tokenizer().encode(text.as_ref(), true).unwrap()
        })
        .collect();
    let seq = encodings.iter().map(|e| e.get_ids().len()).max().unwrap();
    let pad = tokens.handle().pad_token_id();
    let mut ids = Vec::new();
    let mut mask = Vec::new();
    for e in &encodings {
        for i in 0..seq {
            ids.push(e.get_ids().get(i).copied().unwrap_or(pad));
            mask.push(u32::from(i < e.get_ids().len()));
        }
    }
    let rows = texts.len();
    let input = tensorCpu(&[2, rows, seq], DTypeD::U32);
    let bytes: Vec<u8> = ids.iter().chain(&mask).flat_map(|v| v.to_le_bytes()).collect();
    input.region().write(0, &bytes).unwrap();
    let encoder = ctx.encoder(model).unwrap();
    let dimension = encoder.handle().encoder().output_dim();
    let output = tensorCpu(&[rows, dimension], DTypeD::F16);
    encoder.release(Instant::now());
    ctx.encode(model, &input, &output, rows, seq).unwrap();
    let mut raw = vec![0u8; rows * dimension * 2];
    output.region().read(output.offset_bytes(), &mut raw).unwrap();
    raw.chunks_exact(dimension * 2)
        .map(|row| {
            row.chunks_exact(2)
                .map(|c| f16::from_le_bytes([c[0], c[1]]).to_f32())
                .collect()
        })
        .collect()
}
