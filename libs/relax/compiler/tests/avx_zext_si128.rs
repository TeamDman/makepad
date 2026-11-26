//! `_mm256_zextsi128_si256` puts a 128-bit vector in the low half of a 256-bit one and zeroes the
//! high half (zlib-rs's AVX2 adler32 calls it).
#![cfg(target_arch = "x86_64")]
use std::arch::x86_64::*;

#[target_feature(enable = "avx")]
unsafe fn zext(lo: i64, hi: i64) -> [i64; 4] {
    let r = _mm256_zextsi128_si256(_mm_set_epi64x(hi, lo));
    let mut out = [0i64; 4];
    _mm256_storeu_si256(out.as_mut_ptr().cast(), r);
    out
}

#[test]
fn mm256_zextsi128_si256_zeroes_the_high_half() {
    if !std::arch::is_x86_feature_detected!("avx") {
        return;
    }
    assert_eq!(unsafe { zext(-1, 7) }, [-1, 7, 0, 0], "the low half is the input, the high half zero");
}

#[test]
fn mm256_storeu2_writes_high_and_low_to_separate_unaligned_addresses() {
    if !std::arch::is_x86_feature_detected!("avx") {
        return;
    }
    let mut input = [17u8; 32];
    input[16..].fill(29);
    let mut output = [0u8; 40];
    unsafe {
        let lanes = _mm256_loadu_si256(input.as_ptr().cast());
        let hi = output.as_mut_ptr().add(21).cast();
        let lo = output.as_mut_ptr().add(1).cast();
        _mm256_storeu2_m128i(hi, lo, lanes);
    }
    let mut expected = [0u8; 40];
    expected[1..17].fill(17);
    expected[21..37].fill(29);
    assert_eq!(output, expected);
}
