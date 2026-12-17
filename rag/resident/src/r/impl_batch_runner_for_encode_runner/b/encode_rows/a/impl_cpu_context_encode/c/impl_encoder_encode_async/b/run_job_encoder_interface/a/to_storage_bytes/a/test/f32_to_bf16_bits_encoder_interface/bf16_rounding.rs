use crate::r::impl_batch_runner_for_encode_runner::b::encode_rows::a::impl_cpu_context_encode::c::impl_encoder_encode_async::b::run_job_encoder_interface::a::to_storage_bytes::a::f32_to_bf16_bits_encoder_interface::f32_to_bf16_bitsEncoderInterface;

#[test]
fn bf16_rounding() {
    assert_eq!(f32_to_bf16_bitsEncoderInterface(1.0), 0x3F80);
    assert_eq!(f32_to_bf16_bitsEncoderInterface(f32::from_bits(0x3F80_8000)), 0x3F80);
    assert_eq!(f32_to_bf16_bitsEncoderInterface(f32::from_bits(0x3F81_8000)), 0x3F82);
    assert_eq!(f32_to_bf16_bitsEncoderInterface(f32::from_bits(0x3F80_8001)), 0x3F81);
    assert_eq!(f32_to_bf16_bitsEncoderInterface(f32::INFINITY), 0x7F80);
    assert_eq!(f32_to_bf16_bitsEncoderInterface(f32::NEG_INFINITY), 0xFF80);
    let nan = f32_to_bf16_bitsEncoderInterface(f32::NAN);
    assert_eq!(nan & 0x7F80, 0x7F80);
    assert_ne!(nan & 0x007F, 0);
}
