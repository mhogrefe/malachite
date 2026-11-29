// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::gaussian_integer::GaussianInteger;
use crate::integer::Integer;
use crate::natural::factorization::ecpp::fixed::{
    complex_div_integer, complex_mul, complex_one, complex_set_prec, complex_square, real_mul,
    real_sqrt,
};
use crate::natural::factorization::ecpp::fixed_pi::PiCache;
use malachite_base::num::arithmetic::traits::{DivRound, FloorSqrt};
use malachite_base::num::basic::traits::Zero;
use malachite_base::num::conversion::traits::{ExactFrom, SaturatingFrom};
use malachite_base::num::logic::traits::SignificantBits;
use malachite_base::rounding_modes::RoundingMode::*;

const GUARD_BITS: u64 = 24;

// exp(z) at precision p, for z at precision p. The argument is halved s times, the Taylor series
// summed, and the result squared s times, with s about log2 |z| + sqrt(p) / 2; the working
// precision w covers the size of the result, the error amplification of the squarings, and the
// rounding of the terms, and the result is within about one unit in the last place.
//
// The cost is O((sqrt(w) + log |z|) M(w)), where w = p + log2 |exp(z)| + s + 24.
//
// Panics if Re z >= 2^64.
pub fn complex_exp(z: &GaussianInteger, p: u64) -> GaussianInteger {
    // log2 |exp(z)| = Re z log2(e) < 3/2 (floor(Re z) + 1)
    let e = if z.real > 0u32 {
        let floor = u64::exact_from(&(&z.real >> p));
        ((floor + 1) * 3) >> 1
    } else {
        0
    };
    // |Re z|, |Im z| < 2^z_bits
    let z_bits = i64::exact_from(
        z.real
            .significant_bits()
            .max(z.imaginary.significant_bits()),
    ) - i64::exact_from(p);
    let r = ((p + e).floor_sqrt() >> 1).max(1);
    let s = u64::saturating_from(z_bits + 1 + i64::exact_from(r));
    let w = p + e + s + GUARD_BITS;
    // z / 2^s at precision w, exactly
    let zr = z << (w - p - s);
    let mut sum = complex_one(w);
    let mut term = complex_one(w);
    let mut k = 1u64;
    loop {
        term = complex_div_integer(&complex_mul(&term, &zr, w), &Integer::from(k));
        if term == 0u32 {
            break;
        }
        sum += &term;
        k += 1;
    }
    for _ in 0..s {
        sum = complex_square(&sum, w);
    }
    complex_set_prec(&sum, w, p)
}

// exp(pi i num / den) at precision p, for 0 < den <= i64::MAX, with pi from `pi`.
pub fn exp_pi_i_rational(num: i64, den: u64, p: u64, pi: &mut PiCache) -> GaussianInteger {
    let den_i = i64::exact_from(den);
    // num in (-den, den]
    let mut num = num.rem_euclid(den_i << 1);
    if num > den_i {
        num -= den_i << 1;
    }
    let w = p + 8;
    let theta = (pi.get(w) * Integer::from(num))
        .div_round(Integer::from(den), Nearest)
        .0;
    let z = complex_exp(
        &GaussianInteger {
            real: Integer::ZERO,
            imaginary: theta,
        },
        w,
    );
    complex_set_prec(&z, w, p)
}

// floor(4.533 (floor(sqrt(|d|)) + 1) num / (a den)), which is within 1 of an upper bound for
// log2(e) pi sqrt(|d|) num / (a den), the log2 of |exp(-2 pi i k tau)| for k = num / den and tau =
// (-b + sqrt(d)) / (2a). (log2(e) pi < 4.533.)
pub fn cm_height_bits(a: i64, d: i64, num: u64, den: u64) -> u64 {
    let sqrt_d = u128::from(d.unsigned_abs().floor_sqrt()) + 1;
    let n = 4533 * sqrt_d * u128::from(num);
    let q = 1000 * u128::from(a.unsigned_abs()) * u128::from(den);
    u64::exact_from(n / q)
}

// An upper bound for log2 |exp(2 pi i k tau)|, k = num / den, for tau = (-b + sqrt(d)) / (2a):
// log2(e) pi sqrt(|d|) (-k) / a when k < 0, and 0 otherwise.
pub fn cm_exp_bits(a: i64, d: i64, num: i64, den: u64) -> u64 {
    if num >= 0 {
        0
    } else {
        cm_height_bits(a, d, num.unsigned_abs(), den) + 1
    }
}

// exp(2 pi i k tau) at precision p, for k = num / den, den > 0, and tau = (-b + sqrt(d)) / (2a),
// a > 0, d < 0: exp(pi k (-sqrt(|d|) - b i) / a). For k = 1 this is q, for k = 1/24 the q^(1/24)
// of the eta function, and for k = -1 the 1/q of the j function. Pi comes from `pi`.
//
// The cost is that of `complex_exp` at precision p + log2 |exp(2 pi i k tau)| + 16.
pub fn cm_exp(
    a: i64,
    b: i64,
    d: i64,
    num: i64,
    den: u64,
    p: u64,
    pi: &mut PiCache,
) -> GaussianInteger {
    // the error in the argument is multiplied by the size of the result
    let w = p + cm_exp_bits(a, d, num, den) + 16;
    let pi = pi.get(w);
    let sqrt_d = real_sqrt(&(Integer::from(d.unsigned_abs()) << w), w);
    let scale = Integer::from(a) * Integer::from(den);
    let real = (-real_mul(&pi, &sqrt_d, w) * Integer::from(num))
        .div_round(&scale, Nearest)
        .0;
    let imaginary = (-&pi * Integer::from(b) * Integer::from(num))
        .div_round(scale, Nearest)
        .0;
    complex_set_prec(&complex_exp(&GaussianInteger { real, imaginary }, w), w, p)
}
