use std::arch::x86_64::__m256;
use std::arch::x86_64::_mm256_castps256_ps128;
use std::arch::x86_64::_mm256_extractf128_ps;
use std::arch::x86_64::_mm_add_ps;
use std::arch::x86_64::_mm_add_ss;
use std::arch::x86_64::_mm_cvtss_f32;
use std::arch::x86_64::_mm_movehl_ps;
use std::arch::x86_64::_mm_shuffle_ps;

#[target_feature(enable = "avx2,fma")]
    pub(crate) unsafe fn hsum(v: __m256) -> f32 {
        let lo = _mm256_castps256_ps128(v);
        let hi = _mm256_extractf128_ps::<1>(v);
        let s = _mm_add_ps(lo, hi);
        let s = _mm_add_ps(s, _mm_movehl_ps(s, s));
        let s = _mm_add_ss(s, _mm_shuffle_ps::<0x55>(s, s));
        _mm_cvtss_f32(s)
    }
