// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

// Fixed-point arithmetic on limb vectors, for the hot loops of the class polynomial numerics.
//
// A number is a sign and n limbs: one integer limb and n - 1 fractional ones, so that it stands for
// (-1)^sign times the limbs divided by B^(n - 1), where B is the limb base. Because the precision
// is a whole number of limbs, a product is rounded by taking its middle n limbs, with no shifting,
// and the product buffers are allocated once, in a `FixedRing`. Values must stay below B in
// absolute value, which the callers ensure. Every operation rounds to nearest, so the results are
// within about one unit in the last place, as with the arithmetic of `fixed`, which this is a
// faster form of.

use crate::gaussian_integer::GaussianInteger;
use crate::integer::Integer;
use crate::natural::Natural;
use crate::natural::arithmetic::add::{
    limbs_slice_add_limb_in_place, limbs_slice_add_same_length_in_place_left,
};
use crate::natural::arithmetic::add_mul::limbs_slice_add_mul_limb_same_length_in_place_left;
use crate::natural::arithmetic::div_mod::limbs_div_limb_in_place_mod;
use crate::natural::arithmetic::mul::{
    limbs_mul_same_length_to_out, limbs_mul_same_length_to_out_scratch_len,
};
use crate::natural::arithmetic::shl::limbs_slice_shl_in_place;
use crate::natural::arithmetic::shr::limbs_slice_shr_in_place;
use crate::natural::arithmetic::square::{limbs_square_to_out, limbs_square_to_out_scratch_len};
use crate::natural::arithmetic::sub::limbs_sub_same_length_in_place_left;
use crate::natural::factorization::ecpp::eta::pentagonal_signs;
use crate::natural::factorization::ecpp::fixed_pi::PiCache;
use crate::natural::logic::significant_bits::limbs_significant_bits;
use crate::platform::Limb;
use alloc::vec;
use alloc::vec::Vec;
use core::mem::swap;
use malachite_base::num::arithmetic::traits::{CeilingSqrt, FloorRoot, Parity, ShrRound};
use malachite_base::num::basic::integers::PrimitiveInt;
use malachite_base::num::conversion::traits::{ExactFrom, SaturatingFrom};
use malachite_base::num::exponential::traits::FloorLogBase2;
use malachite_base::num::logic::traits::{BitAccess, NotAssign, SignificantBits};
use malachite_base::rounding_modes::RoundingMode::*;
use malachite_base::slices::slice_test_zero;

// The products of integer coefficients in a block of a series are kept below this, so that a sum of
// a block's terms, each below the coefficient bound times 1, fits in the integer limb.
const COEFFICIENT_BOUND: u128 = 1 << 56;

// A real fixed-point number; see the module comment. Zero is never negative.
#[derive(Clone, Debug, Default)]
pub(crate) struct Fixed {
    negative: bool,
    limbs: Vec<Limb>,
}

// A complex fixed-point number.
#[derive(Clone, Debug, Default)]
pub(crate) struct FixedComplex {
    real: Fixed,
    imaginary: Fixed,
}

impl FixedComplex {
    fn set(&mut self, other: &Self) {
        self.real.set(&other.real);
        self.imaginary.set(&other.imaginary);
    }

    // z += w.
    fn add_assign(&mut self, other: &Self) {
        self.real.add_signed(&other.real, false);
        self.imaginary.add_signed(&other.imaginary, false);
    }
}

impl Fixed {
    fn normalize_sign(&mut self) {
        if self.negative && slice_test_zero(&self.limbs) {
            self.negative = false;
        }
    }

    fn set(&mut self, other: &Self) {
        self.negative = other.negative;
        self.limbs.copy_from_slice(&other.limbs);
    }

    fn negate(&mut self) {
        self.negative.not_assign();
        self.normalize_sign();
    }

    // x += y if `subtract` is false, and x -= y otherwise.
    fn add_signed(&mut self, y: &Self, subtract: bool) {
        let y_negative = y.negative != subtract;
        if self.negative == y_negative {
            let carry = limbs_slice_add_same_length_in_place_left(&mut self.limbs, &y.limbs);
            debug_assert!(!carry);
        } else if limbs_sub_same_length_in_place_left(&mut self.limbs, &y.limbs) {
            // |x| < |y|: the limbs hold |x| - |y| + B^n, so negate them to get |y| - |x|, which
            // takes the sign of y
            for x in &mut self.limbs {
                x.not_assign();
            }
            limbs_slice_add_limb_in_place(&mut self.limbs, 1);
            self.negative = y_negative;
        } else {
            self.normalize_sign();
        }
    }

    // x = x / d, rounded to nearest.
    fn div_limb_assign(&mut self, d: Limb) {
        let r = limbs_div_limb_in_place_mod(&mut self.limbs, d);
        if r >= d - r {
            limbs_slice_add_limb_in_place(&mut self.limbs, 1);
        }
        self.normalize_sign();
    }

    // x = 2 x.
    fn double_assign(&mut self) {
        self.shl_assign_small(1);
    }

    // x = x / 2^bits, rounded to nearest.
    fn shr_round_assign(&mut self, bits: u64) {
        if bits == 0 {
            return;
        }
        let n = self.limbs.len();
        let round_index = usize::saturating_from((bits - 1) >> Limb::LOG_WIDTH);
        let round =
            round_index < n && self.limbs[round_index].get_bit((bits - 1) & Limb::WIDTH_MASK);
        let deleted = usize::saturating_from(bits >> Limb::LOG_WIDTH);
        if deleted >= n {
            self.limbs.fill(0);
        } else {
            self.limbs.copy_within(deleted.., 0);
            self.limbs[n - deleted..].fill(0);
            let small_bits = bits & Limb::WIDTH_MASK;
            if small_bits != 0 {
                limbs_slice_shr_in_place(&mut self.limbs[..n - deleted], small_bits);
            }
        }
        if round {
            limbs_slice_add_limb_in_place(&mut self.limbs, 1);
        }
        self.normalize_sign();
    }

    // x = x 2^bits, for 0 < bits < `Limb::WIDTH`.
    fn shl_assign_small(&mut self, bits: u64) {
        let carry = limbs_slice_shl_in_place(&mut self.limbs, bits);
        debug_assert_eq!(carry, 0);
    }

    // |x| += |y| c.
    fn add_mul_magnitude(&mut self, y: &Self, c: Limb) {
        let carry =
            limbs_slice_add_mul_limb_same_length_in_place_left(&mut self.limbs, &y.limbs, c);
        debug_assert_eq!(carry, 0);
    }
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

// The length m of the blocks for a series of `terms` terms with term ratios 1 / f(k): about
// sqrt(terms), but small enough that the product of any m consecutive f(k), for k <= terms, is
// below `COEFFICIENT_BOUND`.
fn block_length(terms: u64, f: &impl Fn(u64) -> u64) -> u64 {
    let mut m = terms.ceiling_sqrt().max(1);
    while m > 1 {
        let mut product = 1u128;
        let mut fits = true;
        for k in terms.saturating_sub(m) + 1..=terms {
            product *= u128::from(f(k));
            if product >= COEFFICIENT_BOUND {
                fits = false;
                break;
            }
        }
        if fits {
            break;
        }
        m -= 1;
    }
    m
}

// The buffers for fixed-point numbers of n limbs.
#[derive(Clone, Debug)]
pub(crate) struct FixedRing {
    n: usize,
    product: Vec<Limb>,
    scratch: Vec<Limb>,
}

impl FixedRing {
    // A ring of numbers with at least `bits` fractional bits.
    pub(crate) fn new(bits: u64) -> Self {
        let n = usize::exact_from(bits.div_ceil(Limb::WIDTH)) + 1;
        Self {
            n,
            product: vec![0; n << 1],
            scratch: vec![
                0;
                limbs_mul_same_length_to_out_scratch_len(n)
                    .max(limbs_square_to_out_scratch_len(n))
            ],
        }
    }

    // The number of fractional bits.
    pub(crate) fn precision(&self) -> u64 {
        u64::exact_from(self.n - 1) << Limb::LOG_WIDTH
    }

    pub(crate) fn zero(&self) -> Fixed {
        Fixed {
            negative: false,
            limbs: vec![0; self.n],
        }
    }

    pub(crate) fn one(&self) -> Fixed {
        let mut x = self.zero();
        x.limbs[self.n - 1] = 1;
        x
    }

    pub(crate) fn complex_zero(&self) -> FixedComplex {
        FixedComplex {
            real: self.zero(),
            imaginary: self.zero(),
        }
    }

    // x / 2^p, rounded to nearest. Requires |x| / 2^p < B.
    pub(crate) fn encode(&self, x: &Integer, p: u64) -> Fixed {
        let precision = self.precision();
        let magnitude = x.unsigned_abs_ref();
        let magnitude = if precision >= p {
            magnitude << (precision - p)
        } else {
            magnitude.shr_round(p - precision, Nearest).0
        };
        let mut limbs = magnitude.to_limbs_asc();
        assert!(limbs.len() <= self.n);
        limbs.resize(self.n, 0);
        let mut result = Fixed {
            negative: *x < 0u32,
            limbs,
        };
        result.normalize_sign();
        result
    }

    // x at precision p, as an integer: x 2^p, rounded to nearest.
    pub(crate) fn decode(&self, x: &Fixed, p: u64) -> Integer {
        let precision = self.precision();
        let magnitude = Natural::from_limbs_asc(&x.limbs);
        let magnitude = if p >= precision {
            magnitude << (p - precision)
        } else {
            magnitude.shr_round(precision - p, Nearest).0
        };
        let y = Integer::from(magnitude);
        if x.negative { -y } else { y }
    }

    pub(crate) fn encode_complex(&self, z: &GaussianInteger, p: u64) -> FixedComplex {
        FixedComplex {
            real: self.encode(&z.real, p),
            imaginary: self.encode(&z.imaginary, p),
        }
    }

    pub(crate) fn decode_complex(&self, z: &FixedComplex, p: u64) -> GaussianInteger {
        GaussianInteger {
            real: self.decode(&z.real, p),
            imaginary: self.decode(&z.imaginary, p),
        }
    }

    // Rounds the 2n-limb product in `self.product` into out.
    fn take_product(&self, out: &mut Fixed, negative: bool) {
        let n = self.n;
        debug_assert_eq!(self.product[(n << 1) - 1], 0);
        out.limbs
            .copy_from_slice(&self.product[n - 1..(n << 1) - 1]);
        if self.product[n - 2].get_highest_bit() {
            limbs_slice_add_limb_in_place(&mut out.limbs, 1);
        }
        out.negative = negative;
        out.normalize_sign();
    }

    // out = x y.
    pub(crate) fn mul(&mut self, out: &mut Fixed, x: &Fixed, y: &Fixed) {
        limbs_mul_same_length_to_out(&mut self.product, &x.limbs, &y.limbs, &mut self.scratch);
        self.take_product(out, x.negative != y.negative);
    }

    // out = x^2.
    pub(crate) fn square(&mut self, out: &mut Fixed, x: &Fixed) {
        limbs_square_to_out(&mut self.product, &x.limbs, &mut self.scratch);
        self.take_product(out, false);
    }

    // x = x y.
    pub(crate) fn mul_assign(&mut self, x: &mut Fixed, y: &Fixed) {
        limbs_mul_same_length_to_out(&mut self.product, &x.limbs, &y.limbs, &mut self.scratch);
        let negative = x.negative != y.negative;
        self.take_product(x, negative);
    }

    // x = x^2.
    pub(crate) fn square_assign(&mut self, x: &mut Fixed) {
        limbs_square_to_out(&mut self.product, &x.limbs, &mut self.scratch);
        self.take_product(x, false);
    }

    // out = x y = (a c - b d) + ((a + b) (c + d) - a c - b d) i, three multiplications, with t, u,
    // and v as scratch.
    pub(crate) fn complex_mul(
        &mut self,
        out: &mut FixedComplex,
        x: &FixedComplex,
        y: &FixedComplex,
        t: &mut Fixed,
        u: &mut Fixed,
        v: &mut Fixed,
    ) {
        // t = a c, out.real = b d
        self.mul(t, &x.real, &y.real);
        self.mul(&mut out.real, &x.imaginary, &y.imaginary);
        // out.imaginary = (a + b) (c + d) - a c - b d
        u.set(&x.real);
        u.add_signed(&x.imaginary, false);
        v.set(&y.real);
        v.add_signed(&y.imaginary, false);
        self.mul(&mut out.imaginary, u, v);
        out.imaginary.add_signed(t, true);
        out.imaginary.add_signed(&out.real, true);
        // out.real = a c - b d
        out.real.negate();
        out.real.add_signed(t, false);
    }

    // out = x^2 = (a + b) (a - b) + 2 a b i, with t and u as scratch.
    pub(crate) fn complex_square(
        &mut self,
        out: &mut FixedComplex,
        x: &FixedComplex,
        t: &mut Fixed,
        u: &mut Fixed,
    ) {
        t.set(&x.real);
        t.add_signed(&x.imaginary, false);
        u.set(&x.real);
        u.add_signed(&x.imaginary, true);
        self.mul(&mut out.real, t, u);
        self.mul(&mut out.imaginary, &x.real, &x.imaginary);
        out.imaginary.double_assign();
    }
}

fn slice_set_zero_fixed(x: &mut Fixed) {
    x.negative = false;
    x.limbs.fill(0);
}

// The table x^0, ..., x^m of a real x >= 0, in the first m + 1 entries of `powers`, which keeps its
// entries between calls.
fn real_power_table(ring: &mut FixedRing, powers: &mut Vec<Fixed>, x: &Fixed, m: usize) {
    while powers.len() <= m {
        powers.push(ring.zero());
    }
    powers[0] = ring.one();
    powers[1].set(x);
    for i in 2..=m {
        let (lo, hi) = powers.split_at_mut(i);
        if i.even() {
            ring.square(&mut hi[0], &lo[i >> 1]);
        } else {
            ring.mul(&mut hi[0], &lo[i - 1], x);
        }
    }
}

// The scratch numbers of `real_series`.
#[derive(Clone, Debug, Default)]
struct SeriesScratch {
    positive: Fixed,
    negative: Fixed,
    block: Fixed,
}

// out = sum_{k < terms} x^k a_k, for x >= 0 with the table x^0, ..., x^m in `powers`, where a_0 = 1
// and a_k = a_{k-1} sign / f(k), sign being -1 if `alternate` and 1 otherwise. This is rectangular
// splitting: each block of m terms is a sum of table entries times integer coefficients, which fit
// in a limb, divided by one more such integer, and the blocks are combined by Horner's rule in x^m,
// one multiplication each. The terms with odd k go to a separate sum when `alternate` is true, so
// that every sum is of magnitudes.
fn real_series(
    ring: &mut FixedRing,
    out: &mut Fixed,
    powers: &[Fixed],
    m: usize,
    terms: u64,
    f: &impl Fn(u64) -> u64,
    alternate: bool,
    scratch: &mut SeriesScratch,
) {
    let m64 = u64::exact_from(m);
    let blocks = terms.div_ceil(m64);
    // block j, times `scale`, into `target`: the sum of the x^i times the signs and the
    // coefficients c_i = f(m j + i + 1) ... f(m j + len - 1) scale, which is sum_{i < len} x^i a_{m
    // j + i} / a_{m j} times c_0, the integer returned
    let block = |j: u64, scale: Limb, target: &mut Fixed, scratch: &mut SeriesScratch| -> Limb {
        let len = m64.min(terms - m64 * j);
        slice_set_zero_fixed(&mut scratch.positive);
        slice_set_zero_fixed(&mut scratch.negative);
        let mut c = scale;
        for i in (0..len).rev() {
            if i != len - 1 {
                c *= Limb::exact_from(f(m64 * j + i + 1));
            }
            let sum = if alternate && i.odd() {
                &mut scratch.negative
            } else {
                &mut scratch.positive
            };
            sum.add_mul_magnitude(&powers[usize::exact_from(i)], c);
        }
        target.set(&scratch.positive);
        target.add_signed(&scratch.negative, true);
        c
    };
    let c = block(blocks - 1, 1, out, scratch);
    out.div_limb_assign(c);
    for j in (0..blocks - 1).rev() {
        // With e = f(m j + 1) ... f(m j + m) and the sum S of the later blocks, the sum from block
        // j on is B_j / c_0 + x^m S sign / e = (B_j f(m j + m) + x^m S sign) / e, since e = c_0 f(m
        // j + m): one division per block.
        ring.mul_assign(out, &powers[m]);
        if alternate && m.odd() {
            out.negate();
        }
        let mut block_sum = core::mem::take(&mut scratch.block);
        let e = block(
            j,
            Limb::exact_from(f(m64 * j + m64)),
            &mut block_sum,
            scratch,
        );
        out.add_signed(&block_sum, false);
        scratch.block = block_sum;
        out.div_limb_assign(e);
    }
}

// The numbers and tables of an evaluation of `eta_reduced` with n-limb numbers, kept between
// evaluations so that one allocates nothing but its conversions.
#[derive(Clone, Debug)]
pub(crate) struct EtaWorkspace {
    ring: FixedRing,
    t: Fixed,
    u: Fixed,
    v: Fixed,
    x: Fixed,
    y: Fixed,
    y2: Fixed,
    e: Fixed,
    sinc: Fixed,
    powers: Vec<Fixed>,
    series: SeriesScratch,
    c: FixedComplex,
    next: FixedComplex,
    q24: FixedComplex,
    q2: FixedComplex,
    q3: FixedComplex,
    q: FixedComplex,
    table: Vec<FixedComplex>,
    sum: FixedComplex,
    block: FixedComplex,
    eta: FixedComplex,
    result: FixedComplex,
    // the signs of the pentagonal series up to the largest exponent needed so far
    signs: Vec<i8>,
}

impl EtaWorkspace {
    fn new(ring: FixedRing) -> Self {
        let zero = ring.zero();
        let complex_zero = ring.complex_zero();
        let series = SeriesScratch {
            positive: zero.clone(),
            negative: zero.clone(),
            block: zero.clone(),
        };
        Self {
            t: zero.clone(),
            u: zero.clone(),
            v: zero.clone(),
            x: zero.clone(),
            y: zero.clone(),
            y2: zero.clone(),
            e: zero.clone(),
            sinc: zero,
            powers: Vec::new(),
            series,
            c: complex_zero.clone(),
            next: complex_zero.clone(),
            q24: complex_zero.clone(),
            q2: complex_zero.clone(),
            q3: complex_zero.clone(),
            q: complex_zero.clone(),
            table: Vec::new(),
            sum: complex_zero.clone(),
            block: complex_zero.clone(),
            eta: complex_zero.clone(),
            result: complex_zero,
            signs: Vec::new(),
            ring,
        }
    }

    // e = exp(x 2^s) for a real x with |x| < 2^-r: the series exp(x), squared s times.
    fn real_exp(&mut self, s: u64, r: u64) {
        let terms = taylor_terms(r, self.ring.precision());
        let f = |k| k;
        let m = usize::exact_from(block_length(terms, &f));
        let negative = self.x.negative;
        self.x.negative = false;
        real_power_table(&mut self.ring, &mut self.powers, &self.x, m);
        real_series(
            &mut self.ring,
            &mut self.e,
            &self.powers,
            m,
            terms,
            &f,
            negative,
            &mut self.series,
        );
        for _ in 0..s {
            self.ring.square_assign(&mut self.e);
        }
    }

    // c = exp(i y 2^s) for a real y with |y| < 2^-r: the series cos(y) and sin(y) / y, in powers of
    // y^2, give exp(i y), which is squared s times.
    fn exp_i(&mut self, s: u64, r: u64) {
        let terms = (taylor_terms(r, self.ring.precision()) >> 1) + 1;
        let f_cos = |k: u64| ((k << 1) - 1) * (k << 1);
        let f_sin = |k: u64| (k << 1) * ((k << 1) + 1);
        let m = usize::exact_from(block_length(terms, &f_sin));
        self.ring.square(&mut self.y2, &self.y);
        real_power_table(&mut self.ring, &mut self.powers, &self.y2, m);
        real_series(
            &mut self.ring,
            &mut self.c.real,
            &self.powers,
            m,
            terms,
            &f_cos,
            true,
            &mut self.series,
        );
        real_series(
            &mut self.ring,
            &mut self.sinc,
            &self.powers,
            m,
            terms,
            &f_sin,
            true,
            &mut self.series,
        );
        self.ring.mul(&mut self.c.imaginary, &self.y, &self.sinc);
        for _ in 0..s {
            self.ring
                .complex_square(&mut self.next, &self.c, &mut self.t, &mut self.u);
            swap(&mut self.c, &mut self.next);
        }
    }

    // The table q^0, ..., q^m of powers of q, for |q| < 1/2, with m about sqrt(k e) for the largest
    // exponent e of q that the pentagonal sums need, for sums that take every k-th power of q. It
    // returns e and m, or `None` if q is zero.
    fn power_table(&mut self, k: usize) -> Option<(usize, usize)> {
        let ring = &mut self.ring;
        if slice_test_zero(&self.q.real.limbs) && slice_test_zero(&self.q.imaginary.limbs) {
            return None;
        }
        let precision = ring.precision();
        // the significant bits of the limbs of x, whose high limbs may be zero
        let fractional_bits = |x: &Fixed| {
            x.limbs
                .iter()
                .rposition(|&l| l != 0)
                .map_or(0, |i| limbs_significant_bits(&x.limbs[..=i]))
        };
        let b = fractional_bits(&self.q.real).max(fractional_bits(&self.q.imaginary));
        // |q| < 2^(b + 1 - precision)
        let lambda = precision.saturating_sub(b + 1).max(1);
        let max_e = usize::exact_from((precision + 2).div_ceil(lambda));
        if self.signs.len() <= max_e {
            self.signs = pentagonal_signs(max_e);
        }
        let m = (k * max_e).isqrt().max(1);
        let table = &mut self.table;
        while table.len() <= m {
            table.push(ring.complex_zero());
        }
        table[0].real = ring.one();
        slice_set_zero_fixed(&mut table[0].imaginary);
        table[1].set(&self.q);
        for i in 2..=m {
            let (lo, hi) = table.split_at_mut(i);
            if i.even() {
                ring.complex_square(&mut hi[0], &lo[i >> 1], &mut self.t, &mut self.u);
            } else {
                ring.complex_mul(
                    &mut hi[0],
                    &lo[i - 1],
                    &self.q,
                    &mut self.t,
                    &mut self.u,
                    &mut self.v,
                );
            }
        }
        Some((max_e, m))
    }

    // sum = sum_{n in Z} (-1)^n q^(k n (3n - 1) / 2), the pentagonal series in q^k, from the table
    // of `power_table` with its e and m: the signs at the pentagonal exponents, summed by Horner's
    // rule in q^m over blocks of the table, as in `eta_sum`.
    fn pentagonal_sum(&mut self, k: usize, max_e: usize, m: usize) {
        let ring = &mut self.ring;
        let signs = &self.signs;
        let table = &self.table;
        let blocks = max_e / m + 1;
        let block = |j: usize, out: &mut FixedComplex| {
            slice_set_zero_fixed(&mut out.real);
            slice_set_zero_fixed(&mut out.imaginary);
            for (v, power) in table[..m].iter().enumerate() {
                let e = m * j + v;
                if e > max_e {
                    break;
                }
                if !e.is_multiple_of(k) {
                    continue;
                }
                match signs[e / k] {
                    1 => out.add_assign(power),
                    -1 => {
                        out.real.add_signed(&power.real, true);
                        out.imaginary.add_signed(&power.imaginary, true);
                    }
                    _ => {}
                }
            }
        };
        block(blocks - 1, &mut self.sum);
        for j in (0..blocks - 1).rev() {
            ring.complex_mul(
                &mut self.next,
                &self.sum,
                &table[m],
                &mut self.t,
                &mut self.u,
                &mut self.v,
            );
            block(j, &mut self.block);
            self.next.add_assign(&self.block);
            swap(&mut self.sum, &mut self.next);
        }
    }

    // sum = sum_{n in Z} (-1)^n q^(n (3n - 1) / 2), for |q| < 1/2.
    fn eta_sum(&mut self) {
        if let Some((max_e, m)) = self.power_table(1) {
            self.pentagonal_sum(1, max_e, m);
        } else {
            self.sum.real = self.ring.one();
            slice_set_zero_fixed(&mut self.sum.imaginary);
        }
    }

    // q24 = exp(re + i im), for re + i im at precision p, re <= 0, with the halvings of `halvings`.
    fn exp(
        &mut self,
        re: &Integer,
        im: &Integer,
        p: u64,
        halvings_re: (u64, u64),
        halvings_im: (u64, u64),
    ) {
        let (s_re, r_re) = halvings_re;
        let (s_im, r_im) = halvings_im;
        if *re == 0u32 {
            self.e = self.ring.one();
        } else {
            self.x = self.ring.encode(re, p + s_re);
            self.real_exp(s_re, r_re);
        }
        if *im == 0u32 {
            self.c.real = self.ring.one();
            slice_set_zero_fixed(&mut self.c.imaginary);
        } else {
            self.y = self.ring.encode(im, p + s_im);
            self.exp_i(s_im, r_im);
        }
        self.ring.mul(&mut self.q24.real, &self.e, &self.c.real);
        self.ring
            .mul(&mut self.q24.imaginary, &self.e, &self.c.imaginary);
    }
}

// out = x^24, with a, t, u, and v as scratch: x^2, x^3, x^6, x^12, x^24.
fn complex_pow_24(
    ring: &mut FixedRing,
    out: &mut FixedComplex,
    x: &FixedComplex,
    a: &mut FixedComplex,
    t: &mut Fixed,
    u: &mut Fixed,
    v: &mut Fixed,
) {
    ring.complex_square(a, x, t, u);
    ring.complex_mul(out, a, x, t, u, v);
    ring.complex_square(a, out, t, u);
    ring.complex_square(out, a, t, u);
    ring.complex_square(a, out, t, u);
    swap(out, a);
}

// The number of halvings s, and the bound 2^-r on the halved argument, for an exponential series of
// an argument at precision p whose absolute value has `bits` significant bits, to be summed with w
// fractional bits: r is about the cube root of w, which balances the squarings against the 2 sqrt(w
// / r) multiplications of the series.
fn halvings(bits: u64, p: u64, w: u64) -> (u64, u64) {
    let r = w.floor_root(3).max(1);
    let size = i64::exact_from(bits) - i64::exact_from(p);
    (u64::saturating_from(size + 1 + i64::exact_from(r)), r)
}

// The extra fractional bits of the ring over the precision asked for, besides one for each squaring
// of an exponential (each of which can double the relative error); the precision asked for already
// has the guard bits of `eta`, which absorb the rest of the rounding.
const GUARD_BITS: u64 = 8;

// q^(1/24) P(q) times `root` at precision w, where q^(1/24) = exp(z) for z = re + i im at precision
// p, with re <= 0, and P(q) = sum_{n in Z} (-1)^n q^(n (3n - 1) / 2). This is the part of eta(tau)
// for a tau in the fundamental domain, times the root of unity of the transformation that took tau
// there. The workspaces in `pi` are used and kept.
//
// It is the same computation as `cm_exp`, `complex_pow`, `eta_sum`, and two `complex_mul`s in
// `eta`, in limb-aligned fixed point.
pub fn eta_reduced(
    re: &Integer,
    im: &Integer,
    p: u64,
    root: &GaussianInteger,
    w: u64,
    pi: &mut PiCache,
) -> GaussianInteger {
    assert!(*re <= 0u32);
    let (s_re, r_re) = halvings(re.significant_bits(), p, w);
    let (s_im, r_im) = halvings(im.significant_bits(), p, w);
    let ring = FixedRing::new(w + s_re.max(s_im) + GUARD_BITS);
    let n = ring.n;
    let workspaces = &mut pi.eta_workspaces;
    if workspaces.len() <= n {
        workspaces.resize(n + 1, None);
    }
    let ws = workspaces[n].get_or_insert_with(|| EtaWorkspace::new(ring));
    // q^(1/24) = exp(re) exp(i im); q = q24^24
    ws.exp(re, im, p, (s_re, r_re), (s_im, r_im));
    complex_pow_24(
        &mut ws.ring,
        &mut ws.q,
        &ws.q24,
        &mut ws.q2,
        &mut ws.t,
        &mut ws.u,
        &mut ws.v,
    );
    ws.eta_sum();
    let ring = &mut ws.ring;
    ring.complex_mul(
        &mut ws.eta,
        &ws.sum,
        &ws.q24,
        &mut ws.t,
        &mut ws.u,
        &mut ws.v,
    );
    let root = ring.encode_complex(root, w);
    ring.complex_mul(
        &mut ws.result,
        &ws.eta,
        &root,
        &mut ws.t,
        &mut ws.u,
        &mut ws.v,
    );
    ring.decode_complex(&ws.result, w)
}

// The numerator N and the denominator D u of j = 2^k N / (D u), at precision w, where N = (P(q)^24
// + 256 q P(q^2)^24)^3, D = P(q^2)^24 P(q)^48, and q = 2^-k u, with u = exp(-t) exp(i r) root. Here
// t, with 0 <= t < 1, and r are at precision p, `root` is a complex number of absolute value 1 at
// precision p, |q| < 1/2, and P(q) = sum_{n in Z} (-1)^n q^(n (3n - 1) / 2). N and D u are bounded
// by small constants, D u is at least about 1/2 in absolute value, and both are within a few units
// in the last place. The workspaces in `pi` are used and kept.
//
// It is the computation of `j_invariant` apart from its argument reduction and division, in
// limb-aligned fixed point.
pub fn j_parts(
    t: &Integer,
    r: &Integer,
    root: &GaussianInteger,
    k: u64,
    p: u64,
    w: u64,
    pi: &mut PiCache,
) -> (GaussianInteger, GaussianInteger) {
    assert!(*t >= 0u32);
    let minus_t = -t;
    let halvings_t = halvings(t.significant_bits(), p, w);
    let halvings_r = halvings(r.significant_bits(), p, w);
    let ring = FixedRing::new(w + halvings_t.0.max(halvings_r.0) + GUARD_BITS);
    let n = ring.n;
    let workspaces = &mut pi.eta_workspaces;
    if workspaces.len() <= n {
        workspaces.resize(n + 1, None);
    }
    let ws = workspaces[n].get_or_insert_with(|| EtaWorkspace::new(ring));
    // c = u = exp(-t) exp(i r) root and q = u / 2^k
    ws.exp(&minus_t, r, p, halvings_t, halvings_r);
    let root = ws.ring.encode_complex(root, p);
    ws.ring
        .complex_mul(&mut ws.c, &ws.q24, &root, &mut ws.t, &mut ws.u, &mut ws.v);
    ws.q.set(&ws.c);
    ws.q.real.shr_round_assign(k);
    ws.q.imaginary.shr_round_assign(k);
    // P(q) in eta and P(q^2) in sum
    if let Some((max_e, m)) = ws.power_table(2) {
        ws.pentagonal_sum(1, max_e, m);
        ws.eta.set(&ws.sum);
        ws.pentagonal_sum(2, max_e, m);
    } else {
        ws.eta.real = ws.ring.one();
        slice_set_zero_fixed(&mut ws.eta.imaginary);
        ws.sum.set(&ws.eta);
    }
    let ring = &mut ws.ring;
    // result = P(q)^24, block = P(q^2)^24
    complex_pow_24(
        ring,
        &mut ws.result,
        &ws.eta,
        &mut ws.q2,
        &mut ws.t,
        &mut ws.u,
        &mut ws.v,
    );
    complex_pow_24(
        ring,
        &mut ws.block,
        &ws.sum,
        &mut ws.q2,
        &mut ws.t,
        &mut ws.u,
        &mut ws.v,
    );
    // q3 = P(q)^24 + 256 q P(q^2)^24, next = N = q3^3
    ring.complex_mul(
        &mut ws.q3, &ws.q, &ws.block, &mut ws.t, &mut ws.u, &mut ws.v,
    );
    ws.q3.real.shl_assign_small(8);
    ws.q3.imaginary.shl_assign_small(8);
    ws.q3.add_assign(&ws.result);
    ring.complex_square(&mut ws.q2, &ws.q3, &mut ws.t, &mut ws.u);
    ring.complex_mul(
        &mut ws.next,
        &ws.q2,
        &ws.q3,
        &mut ws.t,
        &mut ws.u,
        &mut ws.v,
    );
    // sum = D = P(q)^48 P(q^2)^24, q24 = D u
    ring.complex_square(&mut ws.q2, &ws.result, &mut ws.t, &mut ws.u);
    ring.complex_mul(
        &mut ws.sum,
        &ws.q2,
        &ws.block,
        &mut ws.t,
        &mut ws.u,
        &mut ws.v,
    );
    ring.complex_mul(&mut ws.q24, &ws.sum, &ws.c, &mut ws.t, &mut ws.u, &mut ws.v);
    (
        ring.decode_complex(&ws.next, w),
        ring.decode_complex(&ws.q24, w),
    )
}
