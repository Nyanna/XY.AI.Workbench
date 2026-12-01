pub(crate) fn ref_f16(table: &[f64], x: f32) -> u16 {
    let sign = if x.is_sign_negative() { 0x8000u16 } else { 0 };
    if x.is_nan() {
        return sign | 0x7E00;
    }
    let a = (x as f64).abs();
    if a.is_infinite() {
        return sign | 0x7C00;
    }
    let lo = table.partition_point(|v| *v <= a) - 1;
    if lo == 0x7BFF {
        return sign | if a >= (65504.0 + 65536.0) / 2.0 { 0x7C00 } else { 0x7BFF };
    }
    let hi = lo + 1;
    let d_lo = a - table[lo];
    let d_hi = table[hi] - a;
    let pick = if d_lo < d_hi {
        lo
    } else if d_hi < d_lo {
        hi
    } else if lo % 2 == 0 {
        lo
    } else {
        hi
    };
    sign | pick as u16
}
