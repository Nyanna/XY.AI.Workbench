pub(crate) fn ref_bf16(x: f32) -> u16 {
    let bits = x.to_bits();
    let sign = (bits >> 16) as u16 & 0x8000;
    if x.is_nan() {
        return sign | 0x7FC0;
    }
    let upper = (bits >> 16) as u64;
    let lower = (bits & 0xFFFF) as u64;
    let up = lower > 0x8000 || (lower == 0x8000 && upper % 2 == 1);
    (upper + up as u64) as u16
}
