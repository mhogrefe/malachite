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
    real_shr_round, real_sqrt,
};
use crate::natural::factorization::ecpp::fixed_pi::PiCache;
use alloc::vec::Vec;
use malachite_base::num::arithmetic::traits::{
    AddMulAssign, CeilingSqrt, DivRound, FloorRoot, FloorSqrt, MulShrRound, NegAssign, Parity,
    PowerOf2, ShrRound, ShrRoundAssign, SquareAssign, SubMulAssign,
};
use malachite_base::num::basic::traits::{One, Zero};
use malachite_base::num::conversion::traits::{ExactFrom, SaturatingFrom};
use malachite_base::num::exponential::traits::FloorLogBase2;
use malachite_base::num::logic::traits::SignificantBits;
use malachite_base::num::modular::traits::DivisibleBy;
use malachite_base::rounding_modes::RoundingMode::*;

const GUARD_BITS: u64 = 24;

// z c, for an integer c, exactly.
pub fn complex_mul_integer(z: &GaussianInteger, c: &Integer) -> GaussianInteger {
    GaussianInteger {
        real: &z.real * c,
        imaginary: &z.imaginary * c,
    }
}

// sum_{k <= n} x^k / k! at precision w, for |x| < 2^-r, where n is large enough for the tail to be
// below an ulp. The sum is evaluated by rectangular splitting: with x^0, ..., x^m precomputed, m
// about sqrt(n), the terms are grouped in blocks of m, each block is a sum of the x^i with integer
// coefficients divided by one integer, and the blocks are combined by Horner's rule in x^m. This
// takes about 2 sqrt(n) multiplications at precision w, instead of n.
fn exp_taylor(x: &GaussianInteger, r: u64, w: u64) -> GaussianInteger {
    // the smallest n with 2^(-r n) / n! < 2^-(w + 2), using floor(log2(k)) for log2(k)
    let mut n = 0u64;
    let mut bits = 0u64;
    while bits < w + 2 {
        n += 1;
        bits += r + n.floor_log_base_2();
    }
    let terms = n + 1;
    let m = terms.ceiling_sqrt();
    let blocks = terms.div_ceil(m);
    let mut powers = Vec::with_capacity(usize::exact_from(m + 1));
    powers.push(complex_one(w));
    powers.push(x.clone());
    for i in 2..=m {
        let next = if i.even() {
            complex_square(&powers[usize::exact_from(i >> 1)], w)
        } else {
            complex_mul(&powers[usize::exact_from(i - 1)], x, w)
        };
        powers.push(next);
    }
    // block j: sum_{i < len} x^i / ((m j + 1) ... (m j + i)), as a sum with the integer
    // coefficients c_i = (m j + i + 1) ... (m j + len - 1), divided by c_0
    let block = |j: u64| -> GaussianInteger {
        let len = m.min(terms - m * j);
        let mut c = Integer::ONE;
        let mut sum = complex_mul_integer(&powers[usize::exact_from(len - 1)], &c);
        for i in (0..len - 1).rev() {
            c *= Integer::from(m * j + i + 1);
            let power = &powers[usize::exact_from(i)];
            sum.real.add_mul_assign(&power.real, &c);
            sum.imaginary.add_mul_assign(&power.imaginary, &c);
        }
        complex_div_integer(&sum, &c)
    };
    let mut t = block(blocks - 1);
    for j in (0..blocks - 1).rev() {
        // (m j + 1) ... (m j + m)
        let mut e = Integer::ONE;
        for i in 1..=m {
            e *= Integer::from(m * j + i);
        }
        t = complex_div_integer(&complex_mul(&t, &powers[usize::exact_from(m)], w), &e);
        t += block(j);
    }
    t
}

// The number of terms n + 1 of sum_{k <= n} x^k / k! needed for the tail to be below 2^-(w + 2),
// for |x| < 2^-r, using floor(log2(k)) for log2(k).
fn taylor_terms(r: u64, w: u64) -> u64 {
    let mut n = 0u64;
    let mut bits = 0u64;
    while bits < w + 2 {
        n += 1;
        bits += r + n.floor_log_base_2();
    }
    n + 1
}

// The table x^0, ..., x^m at precision w, for real x.
fn real_power_table(x: &Integer, m: u64, w: u64) -> Vec<Integer> {
    let mut powers = Vec::with_capacity(usize::exact_from(m + 1));
    powers.push(Integer::power_of_2(w));
    powers.push(x.clone());
    for i in 2..=m {
        let next = if i.even() {
            let half = &powers[usize::exact_from(i >> 1)];
            half.mul_shr_round(half, w, Nearest).0
        } else {
            (&powers[usize::exact_from(i - 1)])
                .mul_shr_round(x, w, Nearest)
                .0
        };
        powers.push(next);
    }
    powers
}

// sum_{k < terms} x^k a_k at precision w, for real x with the table x^0, ..., x^m in `powers`,
// where a_0 = 1 and a_k = a_{k-1} sign / f(k), sign being -1 if `alternate` and 1 otherwise. This
// is rectangular splitting, as in `exp_taylor`: each block of m terms is a sum of table entries
// with integer coefficients divided by one integer, and the blocks are combined by Horner's rule in
// x^m, one real multiplication each.
fn real_series(
    powers: &[Integer],
    terms: u64,
    f: impl Fn(u64) -> u64,
    alternate: bool,
    w: u64,
) -> Integer {
    let m = u64::exact_from(powers.len() - 1);
    let blocks = terms.div_ceil(m);
    let negative = |i: u64| alternate && i.odd();
    // block j: sum_{i < len} x^i a_{m j + i} / a_{m j}, as a sum with the integer coefficients
    // c_i = f(m j + i + 1) ... f(m j + len - 1), times the signs, divided by c_0
    let block = |j: u64| -> Integer {
        let len = m.min(terms - m * j);
        let mut c = Integer::ONE;
        let mut sum = powers[usize::exact_from(len - 1)].clone();
        if negative(len - 1) {
            sum.neg_assign();
        }
        for i in (0..len - 1).rev() {
            c *= Integer::from(f(m * j + i + 1));
            if negative(i) {
                sum.sub_mul_assign(&powers[usize::exact_from(i)], &c);
            } else {
                sum.add_mul_assign(&powers[usize::exact_from(i)], &c);
            }
        }
        sum.div_round(c, Nearest).0
    };
    let x_m = &powers[usize::exact_from(m)];
    let mut t = block(blocks - 1);
    for j in (0..blocks - 1).rev() {
        // f(m j + 1) ... f(m j + m), and the sign of a_{m (j + 1)} / a_{m j}
        let mut e = Integer::ONE;
        for i in 1..=m {
            e *= Integer::from(f(m * j + i));
        }
        if negative(m) {
            e.neg_assign();
        }
        t = t.mul_shr_round(x_m, w, Nearest).0.div_round(e, Nearest).0;
        t += block(j);
    }
    t
}

// exp(x) at precision p, for real x at precision p with x < 2^62. As in `complex_exp`, the argument
// is halved s times, the series summed, and the result squared s times, but every multiplication
// is real.
//
// The cost is O((w^(1/3) + log |x|) M(w)), where w = p + log2 exp(x) + s + 24.
fn real_exp(x: &Integer, p: u64) -> Integer {
    if *x == 0u32 {
        return Integer::power_of_2(p);
    }
    // log2 exp(x) < 3/2 (floor(x) + 1)
    let e = if *x > 0u32 {
        ((u64::exact_from(&(x >> p)) + 1) * 3) >> 1
    } else {
        0
    };
    let x_bits = i64::exact_from(x.significant_bits()) - i64::exact_from(p);
    let r = (p + e).floor_root(3).max(1);
    let s = u64::saturating_from(x_bits + 1 + i64::exact_from(r));
    let w = p + e + s + GUARD_BITS;
    // x / 2^s at precision w, exactly; |x / 2^s| < 2^-r
    let xr = x << (w - p - s);
    let terms = taylor_terms(r, w);
    let powers = real_power_table(&xr, terms.ceiling_sqrt(), w);
    let mut sum = real_series(&powers, terms, |k| k, false, w);
    for _ in 0..s {
        sum.square_assign();
        sum.shr_round_assign(w, Nearest);
    }
    sum.shr_round(w - p, Nearest).0
}

// exp(i y) = cos y + i sin y at precision p, for real y at precision p with |y| < 2^62: the series
// cos(y / 2^s) and sin(y / 2^s) / (y / 2^s) are summed in (y / 2^s)^2, sharing one table of
// powers, and the result is squared s times, each time with two real multiplications.
//
// The cost is O((p^(1/3) + log |y|) M(w)), where w = p + s + 24.
pub fn exp_i(y: &Integer, p: u64) -> GaussianInteger {
    if *y == 0u32 {
        return complex_one(p);
    }
    let y_bits = i64::exact_from(y.significant_bits()) - i64::exact_from(p);
    let r = p.floor_root(3).max(1);
    let s = u64::saturating_from(y_bits + 1 + i64::exact_from(r));
    let w = p + s + GUARD_BITS;
    // y / 2^s at precision w, exactly; |y / 2^s| < 2^-r
    let yr = y << (w - p - s);
    // the terms of cos and of sin / y, in powers of y^2
    let terms = (taylor_terms(r, w) >> 1) + 1;
    let y2 = (&yr).mul_shr_round(&yr, w, Nearest).0;
    let powers = real_power_table(&y2, terms.ceiling_sqrt(), w);
    let mut cos = real_series(&powers, terms, |k| ((k << 1) - 1) * (k << 1), true, w);
    let sinc = real_series(&powers, terms, |k| (k << 1) * ((k << 1) + 1), true, w);
    let mut sin = yr.mul_shr_round(&sinc, w, Nearest).0;
    for _ in 0..s {
        // (c + s i)^2 = (c + s) (c - s) + 2 c s i
        let next_sin = (&cos).mul_shr_round(&sin, w - 1, Nearest).0;
        cos = (&cos + &sin).mul_shr_round(&cos - &sin, w, Nearest).0;
        sin = next_sin;
    }
    GaussianInteger {
        real: cos.shr_round(w - p, Nearest).0,
        imaginary: sin.shr_round(w - p, Nearest).0,
    }
}

// exp(z) at precision p, for z at precision p with Re z < 2^62 and |Im z| < 2^62, as exp(Re z)
// times exp(i Im z), each computed with real multiplications: about half the work of
// `complex_exp`. The result is within about one unit in the last place.
//
// The cost is O((w^(1/3) + log |z|) M(w)), where w = p + log2 |exp(z)| + 24.
pub fn complex_exp_split(z: &GaussianInteger, p: u64) -> GaussianInteger {
    const EXTRA_BITS: u64 = 8;
    if z.real == 0u32 {
        let pi = p + EXTRA_BITS;
        return complex_set_prec(&exp_i(&(&z.imaginary << EXTRA_BITS), pi), pi, p);
    }
    // log2 exp(Re z) < e
    let e = if z.real > 0u32 {
        ((u64::exact_from(&(&z.real >> p)) + 1) * 3) >> 1
    } else {
        0
    };
    let pe = p + EXTRA_BITS;
    let pc = p + e + EXTRA_BITS;
    let exp_re = real_exp(&(&z.real << EXTRA_BITS), pe);
    let c = exp_i(&(&z.imaginary << (pc - p)), pc);
    let shift = pe + pc - p;
    GaussianInteger {
        real: (&exp_re).mul_shr_round(&c.real, shift, Nearest).0,
        imaginary: exp_re.mul_shr_round(&c.imaginary, shift, Nearest).0,
    }
}

// exp(z) at precision p, for z at precision p. The argument is halved s times, the Taylor series
// summed by rectangular splitting, and the result squared s times, with s about log2 |z| + r and r
// about the cube root of p, which balances the squarings against the 2 sqrt(p / r) multiplications
// of the series; the working precision w covers the size of the result, the error amplification of
// the squarings, and the rounding of the terms, and the result is within about one unit in the last
// place.
//
// The cost is O((w^(1/3) + log |z|) M(w)), where w = p + log2 |exp(z)| + s + 24.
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
    let r = (p + e).floor_root(3).max(1);
    let s = u64::saturating_from(z_bits + 1 + i64::exact_from(r));
    let w = p + e + s + GUARD_BITS;
    // z / 2^s at precision w, exactly; its parts are below 2^-(r + 1), so |z / 2^s| < 2^-r
    let zr = z << (w - p - s);
    let mut sum = exp_taylor(&zr, r, w);
    for _ in 0..s {
        sum = complex_square(&sum, w);
    }
    complex_set_prec(&sum, w, p)
}

// The extra bits that a cached root of unity must have for a request to be served from it: the
// same as `exp_pi_i_rational_direct` computes with.
const ROOT_GUARD_BITS: u64 = 8;

// exp(pi i num / den) at precision p, for 0 < den <= i64::MAX, with pi from `pi`.
//
// When den divides 24, the result is a 48th root of unity, and it comes from the cache in `pi`,
// which holds each one at the largest precision that it was asked for, with some slack. The four
// roots that are 1, i, -1, and -i are exact. The result is within about one unit in the last place
// in every case, but for a given precision it can depend, in the last bit, on what was asked for
// before.
pub fn exp_pi_i_rational(num: i64, den: u64, p: u64, pi: &mut PiCache) -> GaussianInteger {
    if !24u64.divisible_by(den) {
        return exp_pi_i_rational_direct(num, den, p, pi);
    }
    let den_i = i64::exact_from(den);
    let j = usize::exact_from(num.rem_euclid(den_i << 1)) * usize::exact_from(24 / den);
    if j.divisible_by(12) {
        let unit = Integer::power_of_2(p);
        return match j / 12 {
            0 => GaussianInteger {
                real: unit,
                imaginary: Integer::ZERO,
            },
            1 => GaussianInteger {
                real: Integer::ZERO,
                imaginary: unit,
            },
            2 => GaussianInteger {
                real: -unit,
                imaginary: Integer::ZERO,
            },
            _ => GaussianInteger {
                real: Integer::ZERO,
                imaginary: -unit,
            },
        };
    }
    if pi.roots_of_unity.is_empty() {
        pi.roots_of_unity.resize(48, None);
    }
    if let Some((root, precision)) = &pi.roots_of_unity[j]
        && *precision >= p + ROOT_GUARD_BITS
    {
        return complex_set_prec(root, *precision, p);
    }
    // enough slack for the precisions of a computation, which vary by a few percent
    let precision = p + (p >> 3) + 64;
    let root = exp_pi_i_rational_direct(num, den, precision, pi);
    let result = complex_set_prec(&root, precision, p);
    pi.roots_of_unity[j] = Some((root, precision));
    result
}

// exp(pi i num / den) at precision p, for 0 < den <= i64::MAX, with pi from `pi`, computed anew.
fn exp_pi_i_rational_direct(num: i64, den: u64, p: u64, pi: &mut PiCache) -> GaussianInteger {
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
    complex_set_prec(&exp_i(&theta, w), w, p)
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

// The argument 2 pi i k tau of `cm_exp`, and the precision w that it is computed at, which exceeds
// p by the bits of exp(2 pi i k tau) (the error in the argument is multiplied by the size of the
// result) and 16.
pub fn cm_exp_argument(
    a: i64,
    b: i64,
    d: i64,
    num: i64,
    den: u64,
    p: u64,
    pi: &mut PiCache,
) -> (GaussianInteger, u64) {
    let w = p + cm_exp_bits(a, d, num, den) + 16;
    const SQRT_D_ENTRIES: usize = 4;
    let sqrt_d = if let Some((_, sqrt_d, precision)) = pi
        .sqrt_d
        .iter()
        .find(|(cached_d, _, precision)| *cached_d == d && *precision >= w)
    {
        real_shr_round(sqrt_d, precision - w)
    } else {
        // with some slack, for the slightly larger precisions of later forms
        let precision = w + 64;
        let sqrt_d = real_sqrt(&(Integer::from(d.unsigned_abs()) << precision), precision);
        let result = real_shr_round(&sqrt_d, 64);
        pi.sqrt_d.retain(|(cached_d, _, _)| *cached_d != d);
        if pi.sqrt_d.len() == SQRT_D_ENTRIES {
            pi.sqrt_d.remove(0);
        }
        pi.sqrt_d.push((d, sqrt_d, precision));
        result
    };
    let pi = pi.get(w);
    let scale = Integer::from(a) * Integer::from(den);
    let real = (-real_mul(&pi, &sqrt_d, w) * Integer::from(num))
        .div_round(&scale, Nearest)
        .0;
    let imaginary = (-&pi * Integer::from(b) * Integer::from(num))
        .div_round(scale, Nearest)
        .0;
    (GaussianInteger { real, imaginary }, w)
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
    let (z, w) = cm_exp_argument(a, b, d, num, den, p, pi);
    complex_set_prec(&complex_exp_split(&z, w), w, p)
}
