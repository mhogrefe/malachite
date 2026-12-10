// Copyright © 2026 Mikhail Hogrefe
//
// Uses code adopted from the FLINT Library.
//
//      Copyright © 2009 Tom Boothby
//
//      Copyright © 2008, 2009, 2012 William Hart
//
//      Copyright © 2015 Kushagra Singh
//
//      Copyright © 2025 Fredrik Johansson
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL as published by the Free Software Foundation; either version
// 3 of the License, or (at your option any later version. See <https://www.gnu.org/licenses/>.

use crate::fail_on_untested_path;
use crate::num::arithmetic::sqrt::sqrt_rem_2_newton;
use crate::num::arithmetic::traits::{
    DivMod, FloorRoot, Parity, SqrtRem, Square, WrappingAddAssign, WrappingAddMul,
    WrappingMulAssign, WrappingSquare, XMulYToZZ, XXDivModYToQR, XXSubYYToZZ,
};
use crate::num::basic::integers::{PrimitiveInt, USIZE_IS_U32};
use crate::num::basic::unsigneds::PrimitiveUnsigned;
use crate::num::conversion::traits::{ExactFrom, SplitInHalf, WrappingFrom};
use crate::num::factorization::is_prime::{
    RedcContext128, SMALL_ODD_PRIME_LIMIT, is_odd_prime_small, is_prime_odd_no_trial, redc_context,
    redc_context_128, redc_fast_mul, redc_mul, redc_mul_128, sqrt_f64, to_redc_128,
};
use crate::num::factorization::primes::SMALL_PRIMES;
use crate::num::factorization::qsieve::factor::u128_qsieve_factor;
use crate::num::factorization::traits::{ExpressAsPower, Factor, IsPrime, Primes, RemovePower};
use crate::num::logic::traits::{BitAccess, LeadingZeros, SignificantBits};
use crate::num::modular::traits::{
    ModAdd, ModAddAssign, ModInverse, ModPowerOf2, ModSub, ModSubAssign,
};
use crate::num::number_theory::traits::Gcd;
use core::cmp::{max, min};
use core::mem::swap;

pub(crate) const MAX_FACTORS_IN_U8: usize = 4;
pub(crate) const MAX_FACTORS_IN_U16: usize = 6;
pub(crate) const MAX_FACTORS_IN_U32: usize = 9;
pub(crate) const MAX_FACTORS_IN_U64: usize = 15;
pub(crate) const MAX_FACTORS_IN_USIZE: usize = 15;
pub(crate) const MAX_FACTORS_IN_U128: usize = 26;

/// A struct that contains the prime factorization of an integer. See implementations of the
/// [`Factor`] trait for more information.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Factors<T: PrimitiveUnsigned, const N: usize> {
    factors: [T; N],
    exponents: [u8; N],
}

/// An iterator over [`Factors`].
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct FactorsIterator<T: PrimitiveUnsigned, const N: usize> {
    i: usize,
    factors: Factors<T, N>,
}

impl<T: PrimitiveUnsigned, const N: usize> Iterator for FactorsIterator<T, N> {
    type Item = (T, u8);

    fn next(&mut self) -> Option<(T, u8)> {
        let e = *self.factors.exponents.get(self.i)?;
        if e == 0 {
            return None;
        }
        let f = self.factors.factors[self.i];
        self.i += 1;
        Some((f, e))
    }
}

impl<T: PrimitiveUnsigned, const N: usize> IntoIterator for Factors<T, N> {
    type IntoIter = FactorsIterator<T, N>;
    type Item = (T, u8);

    fn into_iter(self) -> FactorsIterator<T, N> {
        FactorsIterator {
            i: 0,
            factors: self,
        }
    }
}

impl<T: PrimitiveUnsigned, const N: usize> Factors<T, N> {
    const fn new() -> Self {
        Self {
            factors: [T::ZERO; N],
            exponents: [0; N],
        }
    }

    // This takes linear time in the number of factors, but that's ok because the number of factors
    // is small.
    //
    // This is n_factor_insert from ulong_extras/factor_insert.c, FLINT 3.7.0-dev, but it also
    // ensures that the factors are ordered least to greatest.
    fn insert(&mut self, factor: T, exp: u8) {
        let mut inserting = false;
        let mut previous_f = T::ZERO;
        let mut previous_e = 0;
        for (f, e) in self.factors.iter_mut().zip(self.exponents.iter_mut()) {
            if inserting {
                swap(&mut previous_f, f);
                swap(&mut previous_e, e);
                if previous_e == 0 {
                    break;
                }
            } else if *e == 0 {
                *f = factor;
                *e = exp;
                break;
            } else if *f == factor {
                *e += exp;
                break;
            } else if *f > factor {
                previous_f = *f;
                previous_e = *e;
                *f = factor;
                *e = exp;
                inserting = true;
            }
        }
    }
}

type FactorsU8 = Factors<u8, MAX_FACTORS_IN_U8>;
type FactorsU16 = Factors<u16, MAX_FACTORS_IN_U16>;
type FactorsU32 = Factors<u32, MAX_FACTORS_IN_U32>;
type FactorsU64 = Factors<u64, MAX_FACTORS_IN_U64>;
type FactorsUsize = Factors<usize, MAX_FACTORS_IN_USIZE>;
type FactorsU128 = Factors<u128, MAX_FACTORS_IN_U128>;

const POWER235_MOD63: [u8; 63] = [
    7, 7, 4, 0, 5, 4, 0, 5, 6, 5, 4, 4, 0, 4, 4, 0, 5, 4, 5, 4, 4, 0, 5, 4, 0, 5, 4, 6, 7, 4, 0, 4,
    4, 0, 4, 6, 7, 5, 4, 0, 4, 4, 0, 5, 4, 4, 5, 4, 0, 5, 4, 0, 4, 4, 4, 6, 4, 0, 5, 4, 0, 4, 6,
];
const POWER235_MOD61: [u8; 61] = [
    7, 7, 0, 3, 1, 1, 0, 0, 2, 3, 0, 6, 1, 5, 5, 1, 1, 0, 0, 1, 3, 4, 1, 2, 2, 1, 0, 3, 2, 4, 0, 0,
    4, 2, 3, 0, 1, 2, 2, 1, 4, 3, 1, 0, 0, 1, 1, 5, 5, 1, 6, 0, 3, 2, 0, 0, 1, 1, 3, 0, 7,
];
const POWER235_MOD44: [u8; 44] = [
    7, 7, 0, 2, 3, 3, 0, 2, 2, 3, 0, 6, 7, 2, 0, 2, 3, 2, 0, 2, 3, 6, 0, 6, 2, 3, 0, 2, 2, 2, 0, 2,
    6, 7, 0, 2, 3, 3, 0, 2, 2, 2, 0, 6,
];
const POWER235_MOD31: [u8; 31] =
    [7, 7, 3, 0, 3, 5, 4, 1, 3, 1, 1, 0, 0, 0, 1, 2, 3, 0, 1, 1, 1, 0, 0, 2, 0, 5, 4, 2, 1, 2, 6];

// This is n_factor_power235 when FLINT64 is true, from ulong_extras/factor_power235.c, FLINT
// 3.7.0-dev, returning y and exp. Fifth powers are not checked for, because this function is only
// called on values with no prime factor less than 65537, and 65537^5 is greater than 2^64.
fn factor_power23_u64(n: u64) -> (u64, u8) {
    let mut t = POWER235_MOD31[(n % 31) as usize];
    if t == 0 {
        return (0, 0);
    };
    t &= POWER235_MOD44[(n % 44) as usize];
    if t == 0 {
        return (0, 0);
    };
    t &= POWER235_MOD61[(n % 61) as usize];
    if t == 0 {
        return (0, 0);
    };
    t &= POWER235_MOD63[(n % 63) as usize];
    if t.odd() {
        let (y, r) = n.sqrt_rem();
        if r == 0 {
            return (y, 2);
        }
    }
    if t & 2 != 0 {
        let y = n.floor_root(3);
        if n == y.pow(3) {
            return (y, 3);
        }
    }
    (0, 0)
}

// Returns the floor of the square root of a. The floating-point root is never too small, and is too
// large by at most 1, which the comparison corrects; 2^32 is the one root too large for a `u64`
// square.
//
// This is n_sqrt from ulong_extras/sqrt.c, FLINT 3.7.0-dev, where FLINT64 is true.
#[inline]
fn floor_sqrt_float(a: u64) -> u64 {
    let mut s = sqrt_f64(a as f64) as u64;
    if s.wrapping_mul(s) > a {
        s -= 1;
    }
    if s == 1 << 32 {
        s -= 1;
    }
    s
}

// Returns the square root of x if x is a perfect square, for x < 2^57. The rounded floating-point
// root of a square is exact, since the error in the conversion of x and in the square root is far
// below 1/2; a non-square is never accepted, since the root is checked by squaring. In Hart's
// one-line method, x = (floor(sqrt(m)) + 1)^2 - m for some m < 2^64, so x <= 2 sqrt(m) + 1 < 2^34;
// in SQUFOF, x < 2 sqrt(N) < 2^57, where N < 2^112 is the multiplied input.
//
// This is n_is_square_and_get_sqrt from ulong_extras/factor_one_line.c and
// ulong_extras/factor_SQUFOF.c, FLINT 3.7.0-dev.
#[inline]
fn square_and_sqrt(x: u64) -> Option<u64> {
    let s = (sqrt_f64(x as f64) + 0.5) as u64;
    if x == s.wrapping_mul(s) {
        Some(s)
    } else {
        None
    }
}

const FLINT_ONE_LINE_MULTIPLIER: u32 = 480;

// Hart's one-line factoring method: for k = 1, 2, ..., with m = 480kn and s = floor(sqrt(m)) + 1,
// looks for s^2 - m = t^2 and returns gcd(n, s - t): a factor of n greater than 1, and less than n
// when n > 2^25 and `iters` <= 40000, or 0 if no factor is found within `iters` steps or before m
// overflows. Takes O(iters) time.
//
// This is n_factor_one_line when FLINT64 is true, from ulong_extras/factor_one_line.c, FLINT
// 3.7.0-dev.
fn factor_one_line_u64(mut n: u64, iters: usize) -> u64 {
    let orig_n = n;
    n.wrapping_mul_assign(const { FLINT_ONE_LINE_MULTIPLIER as u64 });
    let mut iin = 0;
    let mut inn = n;
    for _ in 0..iters {
        if iin >= inn {
            break;
        }
        let mut sqrti = floor_sqrt_float(inn) + 1;
        let square = sqrti.square();
        let mmod = square - inn;
        if let Some(factor) = square_and_sqrt(mmod) {
            sqrti -= factor;
            let factor = orig_n.gcd(sqrti);
            if factor != 1 {
                return factor;
            }
        }
        iin = inn;
        inn.wrapping_add_assign(n);
    }
    0
}

// Returns the floor of the square root of xs_hi * 2^64 + xs_lo, the low limb of the remainder, and
// the number of limbs of the remainder (0, 1, or 2). Requires xs_hi != 0.
//
// This is equivalent to `mpn_sqrtrem` from `mpn/generic/sqrtrem.c`, GMP 6.2.1, where `rp` is not
// `NULL`, `Limb == u64`, and the input has two limbs whose high limb is nonzero.
fn limbs_sqrt_rem_to_out_u64(xs_hi: u64, xs_lo: u64) -> (u64, u64, usize) {
    debug_assert_ne!(xs_hi, 0);
    let shift = LeadingZeros::leading_zeros(xs_hi) >> 1;
    if shift == 0 {
        let (sqrt, rem_hi, rem_lo) = sqrt_rem_2_newton::<u64, i64>(xs_hi, xs_lo);
        (
            sqrt,
            rem_lo,
            if rem_hi { 2 } else { usize::from(rem_lo != 0) },
        )
    } else {
        let two_shift = shift << 1;
        let hi = (xs_hi << two_shift) | (xs_lo >> (u64::WIDTH - two_shift));
        let sqrt = sqrt_rem_2_newton::<u64, i64>(hi, xs_lo << two_shift).0 >> shift;
        let rem = xs_lo.wrapping_sub(sqrt.wrapping_square());
        (sqrt, rem, usize::from(rem != 0))
    }
}

const FACTOR_SQUFOF_ITERS: usize = 50_000;
const FACTOR_ONE_LINE_ITERS: usize = 40_000;

// Shanks' square forms factorization of n = n_hi * 2^64 + n_lo: expands the continued fraction of
// sqrt(n) looking for a square form, then reverses from it. Returns a factor of n, possibly
// trivial, or 0 if either stage takes more than `max_iters` steps or no usable square form is
// found. Takes O(max_iters) time.
//
// This is _ll_factor_SQUFOF when FLINT64 is true, from ulong_extras/factor_SQUFOF.c, FLINT
// 3.7.0-dev.
fn ll_factor_squfof_u64(n_hi: u64, n_lo: u64, max_iters: usize) -> u64 {
    let (mut sqrt_lo, mut rem_lo, num) = if n_hi != 0 {
        limbs_sqrt_rem_to_out_u64(n_hi, n_lo)
    } else {
        let (sqrt_lo, rem_lo) = n_lo.sqrt_rem();
        (sqrt_lo, rem_lo, usize::from(sqrt_lo != 0))
    };
    let sqroot = sqrt_lo;
    let mut p = sqroot;
    let mut q = rem_lo;
    if q == 0 || num == 0 {
        return sqroot;
    }
    let l = 1 + (floor_sqrt_float(p << 1) << 1);
    let l2 = l >> 1;
    let mut qupto = 0;
    let mut qlast = 1u64;
    let mut qarr = [0; 50];
    let mut r = 0;
    let mut finished_loop = true;
    for i in 0..max_iters {
        let iq = (sqroot + p) / q;
        let pnext = iq * q - p;
        if q <= l {
            if q.even() {
                qarr[qupto] = q >> 1;
                qupto += 1;
                if qupto >= 50 {
                    return 0;
                }
            } else if q <= l2 {
                qarr[qupto] = q;
                qupto += 1;
                if qupto >= 50 {
                    return 0;
                }
            }
        }
        let t = qlast.wrapping_add_mul(iq, p.wrapping_sub(pnext));
        qlast = q;
        q = t;
        p = pnext;
        if i.odd() {
            continue;
        }
        let Some(sqrt) = square_and_sqrt(q) else {
            continue;
        };
        r = sqrt;
        if qupto == 0 {
            finished_loop = false;
            break;
        }
        let mut done = true;
        for &q in &qarr[..qupto] {
            if r == q {
                done = false;
                break;
            }
        }
        if done {
            finished_loop = false;
            break;
        }
        if r == 1 {
            return 0;
        }
    }
    if finished_loop {
        return 0;
    }
    qlast = r;
    p = p + r * ((sqroot - p) / r);
    let rem_hi;
    (rem_hi, rem_lo) = u64::x_mul_y_to_zz(p, p);
    let sqrt_hi;
    (sqrt_hi, sqrt_lo) = u64::xx_sub_yy_to_zz(n_hi, n_lo, rem_hi, rem_lo);
    // FLINT divides with udiv_qrnnd, which requires the quotient to fit in a limb; when it does
    // not, which can only happen for inputs much larger than the 72 bits that FLINT applies SQUFOF
    // to, its result is undefined (a trap on x86-64, an arbitrary value elsewhere). Report failure
    // instead.
    if sqrt_hi >= qlast {
        return 0;
    }
    q = if sqrt_hi != 0 {
        let norm = LeadingZeros::leading_zeros(qlast);
        u64::xx_div_mod_y_to_qr(
            (sqrt_hi << norm) + (sqrt_lo >> (u64::WIDTH - norm)),
            sqrt_lo << norm,
            qlast << norm,
        )
        .0
    } else {
        sqrt_lo / qlast
    };
    let mut finished_loop = true;
    for _ in 0..max_iters {
        let iq = (sqroot + p) / q;
        let pnext = iq * q - p;
        if p == pnext {
            finished_loop = false;
            break;
        }
        let t = qlast.wrapping_add_mul(iq, p.wrapping_sub(pnext));
        qlast = q;
        q = t;
        p = pnext;
    }
    if finished_loop {
        0
    } else if q.even() {
        q >> 1
    } else {
        q
    }
}

// Finds a factor of n by SQUFOF, applied to n and then to k n for each odd prime k less than 1024
// until one succeeds. Returns the factor found, or 0 if every attempt fails. A factor found with a
// multiplier is never 1 or n; one found without a multiplier is returned unchecked, as in FLINT.
// Takes O(iters) time per attempt, with at most 171 multipliers.
//
// This is n_factor_SQUFOF when FLINT64 is true, from ulong_extras/factor_SQUFOF.c, FLINT 3.7.0-dev.
crate_test_fn! {u64_factor_squfof(n: u64, iters: usize) -> u64 {
    ll_factor_squfof(0, n, iters)
}}

// The bound on the multipliers, in bits, so that the multiplied n stays within two limbs.
//
// This is MAX_MULTIPLIER_BITS from ulong_extras/factor_SQUFOF.c, FLINT 3.7.0-dev.
const MAX_MULTIPLIER_BITS: u64 = 16;

// This is n_ll_factor_SQUFOF when FLINT64 is true, from ulong_extras/factor_SQUFOF.c, FLINT
// 3.7.0-dev.
fn ll_factor_squfof(n_hi: u64, n_lo: u64, iters: usize) -> u64 {
    let mut factor = ll_factor_squfof_u64(n_hi, n_lo, iters);
    if n_hi >= const { 1 << (u64::WIDTH - MAX_MULTIPLIER_BITS) } {
        return 0;
    }
    let mut finished_loop = true;
    for &p in &SMALL_PRIMES[1..] {
        if factor != 0 {
            finished_loop = false;
            break;
        }
        let multiplier = u64::from(p);
        let (mut multn_1, multn_0) = u64::x_mul_y_to_zz(multiplier, n_lo);
        multn_1.wrapping_add_assign(multiplier.wrapping_mul(n_hi));
        factor = ll_factor_squfof_u64(multn_1, multn_0, iters);
        if factor != 0 {
            let (quot, rem) = factor.div_mod(multiplier);
            if rem == 0 {
                factor = quot;
            }
            if factor == 1 || (factor == n_lo && n_hi == 0) {
                factor = 0;
            }
        }
    }
    if finished_loop { 0 } else { factor }
}

#[doc(hidden)]
pub fn u128_factor_squfof(n: u128, iters: usize) -> u64 {
    let (n_hi, n_lo) = n.split_in_half();
    ll_factor_squfof(n_hi, n_lo, iters)
}

// The number of primes less than 2^16. Trial division by all of them factors a `u32` completely.
//
// This is FLINT_FACTOR_TRIAL_PRIMES from ulong_extras.h, FLINT 3.7.0-dev.
const FACTOR_TRIAL_PRIMES: usize = 6542;

// This is FLINT_FACTOR_TRIAL_PRIMES_BEFORE_PRIMALITY_TEST from ulong_extras.h, FLINT 3.7.0-dev.
const FACTOR_TRIAL_PRIMES_BEFORE_PRIMALITY_TEST: usize = 64;

// This is FLINT_FACTOR_TRIAL_CUTOFF from ulong_extras.h, FLINT 3.7.0-dev, where FLINT_BITS is 64.
const FACTOR_TRIAL_CUTOFF: u64 = 65537 * 65537;

// This is FLINT_FACTOR_ONE_LINE_MAX from ulong_extras.h, FLINT 3.7.0-dev.
const FACTOR_ONE_LINE_MAX: u64 = 1 << 50;

// This is FLINT_FACTOR_POLLARD_BRENT_MIN from ulong_extras.h, FLINT 3.7.0-dev.
const FACTOR_POLLARD_BRENT_MIN: u64 = 1 << 38;

// This is FLINT_FACTOR_POLLARD_BRENT_ITERS from ulong_extras.h, FLINT 3.7.0-dev.
pub(crate) const FACTOR_POLLARD_BRENT_ITERS: u64 = 32768;

// The primes less than 2^16, in increasing order.
const fn trial_primes() -> [u16; FACTOR_TRIAL_PRIMES] {
    let mut composite = [false; 1 << 16];
    let mut primes = [0; FACTOR_TRIAL_PRIMES];
    let mut count = 0;
    let mut n = 2;
    while n < 1 << 16 {
        if !composite[n] {
            primes[count] = n as u16;
            count += 1;
            let mut m = n * n;
            while m < 1 << 16 {
                composite[m] = true;
                m += n;
            }
        }
        n += 1;
    }
    primes
}

// This is flint_trial_primes from ulong_extras/factor_tables.h, FLINT 3.7.0-dev, computed rather
// than listed.
#[doc(hidden)]
pub static TRIAL_PRIMES: [u16; FACTOR_TRIAL_PRIMES] = trial_primes();

// For each odd prime p less than 2^16, the inverse of p modulo 2^32 and the floor of (2^32 - 1) /
// p: n is divisible by p exactly when n times the inverse, modulo 2^32, is at most the floor. The
// entry for 2 is unused.
const fn trial_inverses_32() -> [(u32, u32); FACTOR_TRIAL_PRIMES] {
    let primes = trial_primes();
    let mut inverses = [(0, 0); FACTOR_TRIAL_PRIMES];
    let mut i = 1;
    while i < FACTOR_TRIAL_PRIMES {
        let p = primes[i] as u32;
        // correct to 5 bits, then Newton's iteration to 10, 20, and 40 bits
        let mut inverse = p.wrapping_mul(3) ^ 2;
        let mut j = 0;
        while j < 3 {
            inverse = inverse.wrapping_mul(2u32.wrapping_sub(p.wrapping_mul(inverse)));
            j += 1;
        }
        inverses[i] = (inverse, u32::MAX / p);
        i += 1;
    }
    inverses
}

// This is flint_trial_primes_inv1 and flint_trial_primes_inv2 from ulong_extras/factor_tables.h,
// FLINT 3.7.0-dev, where FLINT_BITS is 32, computed rather than listed.
#[doc(hidden)]
pub static TRIAL_INVERSES_32: [(u32, u32); FACTOR_TRIAL_PRIMES] = trial_inverses_32();

// For each odd prime p less than 2^16, the inverse of p modulo 2^64 and the floor of (2^64 - 1) /
// p: n is divisible by p exactly when n times the inverse, modulo 2^64, is at most the floor. The
// entry for 2 is unused.
const fn trial_inverses_64() -> [(u64, u64); FACTOR_TRIAL_PRIMES] {
    let primes = trial_primes();
    let mut inverses = [(0, 0); FACTOR_TRIAL_PRIMES];
    let mut i = 1;
    while i < FACTOR_TRIAL_PRIMES {
        let p = primes[i] as u64;
        // correct to 5 bits, then Newton's iteration to 10, 20, 40, and 80 bits
        let mut inverse = p.wrapping_mul(3) ^ 2;
        let mut j = 0;
        while j < 4 {
            inverse = inverse.wrapping_mul(2u64.wrapping_sub(p.wrapping_mul(inverse)));
            j += 1;
        }
        inverses[i] = (inverse, u64::MAX / p);
        i += 1;
    }
    inverses
}

// This is flint_trial_primes_inv1 and flint_trial_primes_inv2 from ulong_extras/factor_tables.h,
// FLINT 3.7.0-dev, where FLINT_BITS is 64, computed rather than listed.
#[doc(hidden)]
pub static TRIAL_INVERSES_64: [(u64, u64); FACTOR_TRIAL_PRIMES] = trial_inverses_64();

// For each odd prime p less than 2^16, 2^32, 2^64, and 2^96 modulo p. The entry for 2 is unused.
const fn trial_word_powers() -> [[u16; 3]; FACTOR_TRIAL_PRIMES] {
    let primes = trial_primes();
    let mut powers = [[0; 3]; FACTOR_TRIAL_PRIMES];
    let mut i = 1;
    while i < FACTOR_TRIAL_PRIMES {
        let p = primes[i] as u64;
        let m1 = (1 << 32) % p;
        let m2 = m1 * m1 % p;
        let m3 = m2 * m1 % p;
        powers[i] = [m1 as u16, m2 as u16, m3 as u16];
        i += 1;
    }
    powers
}

static TRIAL_WORD_POWERS: [[u16; 3]; FACTOR_TRIAL_PRIMES] = trial_word_powers();

// Is x divisible by the trial prime p with the given TRIAL_WORD_POWERS and TRIAL_INVERSES_64
// entries? x is congruent modulo p to y = w_0 + w_1 m_1 + w_2 m_2 + w_3 m_3, where the w_k are the
// 32-bit words of x and m_k = 2^(32 k) mod p < 2^16, so y < 2^50, and the divisibility of y is
// tested with the inverse of p modulo 2^64.
#[inline]
fn u128_divisible_by_trial_prime(
    x: u128,
    [m1, m2, m3]: [u16; 3],
    (inv1, inv2): (u64, u64),
) -> bool {
    let w = |k: u64| u64::wrapping_from(x >> (k << 5)).mod_power_of_2(32);
    let y = w(0) + w(1) * u64::from(m1) + w(2) * u64::from(m2) + w(3) * u64::from(m3);
    y.wrapping_mul(inv1) <= inv2
}

// Finds the first prime among the primes less than 2^16 with indices in [start, stop) (2 has index
// 0, so start must be positive) that divides x, returning its index and the prime.
//
// FLINT's window can extend past the primes less than 2^16, but not for an input of at most two
// limbs: the window only advances past a prime that is found, by at most 1000 primes, so reaching
// index 6542 takes at least six primes found, at indices of at least 541, 1541, ..., 5541. Their
// product exceeds 2^86, and the search only continues while the remaining cofactor is at least
// 2^64, which would make the input more than 2^150.
fn u128_trial_divide(x: u128, start: usize, stop: usize) -> Option<(usize, u64)> {
    let stop = stop.min(FACTOR_TRIAL_PRIMES);
    let k = TRIAL_WORD_POWERS[start..stop]
        .iter()
        .zip(&TRIAL_INVERSES_64[start..stop])
        .position(|(&m, &inv)| u128_divisible_by_trial_prime(x, m, inv))?;
    let i = start + k;
    Some((i, u64::from(TRIAL_PRIMES[i])))
}

// The word types that trial division by the primes less than 2^16 applies to, with their tables of
// inverses.
trait TrialDivisionWord: PrimitiveUnsigned {
    fn trial_inverse(i: usize) -> (Self, Self);
}

impl TrialDivisionWord for u32 {
    #[inline]
    fn trial_inverse(i: usize) -> (Self, Self) {
        TRIAL_INVERSES_32[i]
    }
}

impl TrialDivisionWord for u64 {
    #[inline]
    fn trial_inverse(i: usize) -> (Self, Self) {
        TRIAL_INVERSES_64[i]
    }
}

// Removes the i-th trial prime from x, recording it. Returns true when the factorization is
// complete.
//
// This is REMOVE_ODD_TRIAL_PRIME from ulong_extras/factor.c, FLINT 3.7.0-dev.
#[inline(always)]
fn remove_odd_trial_prime<T: TrialDivisionWord, const N: usize>(
    factors: &mut Factors<T, N>,
    x: &mut T,
    i: usize,
) -> bool {
    let (inv1, inv2) = T::trial_inverse(i);
    // This is n_divisible_odd_gm from ulong_extras.h, FLINT 3.7.0-dev.
    if x.wrapping_mul(inv1) <= inv2 {
        let mut exp = 1;
        x.wrapping_mul_assign(inv1);
        while x.wrapping_mul(inv1) <= inv2 {
            exp += 1;
            x.wrapping_mul_assign(inv1);
        }
        factors.insert(T::wrapping_from(TRIAL_PRIMES[i]), exp);
        if *x == T::ONE {
            return true;
        }
        let x_64: u64 = x.wrapping_into();
        if x_64 < SMALL_ODD_PRIME_LIMIT && is_odd_prime_small(x_64) {
            factors.insert(*x, 1);
            return true;
        }
    }
    false
}

// This is n_sqr_and_add_a and n_sqr_and_add_a_fast from ulong_extras/factor_pollard_brent.c, FLINT
// 3.7.0-dev; `mul` is nmod_redc_mul or nmod_redc_fast_mul. The sum has a negligible chance of not
// being reduced, which is fine.
#[inline]
fn square_and_add<M: Fn(u64, u64) -> u64>(y: u64, a: u64, mul: &M) -> u64 {
    mul(y, y).wrapping_add(a)
}

// The body of n_factor_pollard_brent_single from ulong_extras/factor_pollard_brent.c, FLINT
// 3.7.0-dev, which FLINT writes out twice, once for each of `nmod_redc_mul` and
// `nmod_redc_fast_mul`. Returns the gcd found: 1 or n when the search failed.
fn pollard_brent_single_helper<M: Fn(u64, u64) -> u64>(
    n: u64,
    a: u64,
    xi: u64,
    max_iters: u64,
    mul: &M,
) -> u64 {
    let mut q = 1;
    let mut factor;
    let mut y = xi;
    let mut x;
    let mut ys;
    let m = 100;
    let mut iter = 1;
    loop {
        x = y;
        let mut k = 0;
        for _ in 0..iter {
            y = square_and_add(y, a, mul);
        }
        let mut j;
        loop {
            let minval = min(iter - k, m);
            ys = y;
            for _ in 0..minval {
                y = square_and_add(y, a, mul);
                q = mul(q, x.abs_diff(y));
            }
            factor = if q == 0 { n } else { q.gcd(n) };
            k += m;
            j = factor == 1;
            if k >= iter || !j {
                break;
            }
        }
        if iter > max_iters {
            break;
        }
        iter <<= 1;
        if !j {
            break;
        }
    }
    if factor == n {
        // FLINT also computes gcd(q, n) here on every pass, but overwrites it unused.
        loop {
            ys = square_and_add(ys, a, mul);
            factor = x.abs_diff(ys).gcd(n);
            if factor != 1 {
                break;
            }
        }
    }
    factor
}

// Pollard's rho method with Brent's cycle detection, iterating y -> y^2 + a from y = xi, where the
// squaring is a Montgomery multiplication modulo n (so the map is y -> y^2 / 2^64 + a), and
// accumulating products of differences between gcds. The cycle length doubles until it exceeds
// `max_iters`. Returns a factor of n other than 1 and n if one is found, and None otherwise,
// including for n < 4 and for even n. Takes O(max_iters) multiplications modulo n.
//
// This is n_factor_pollard_brent_single from ulong_extras/factor_pollard_brent.c, FLINT 3.7.0-dev,
// returning the factor if one is found.
#[doc(hidden)]
pub fn u64_factor_pollard_brent_single(n: u64, ai: u64, xi: u64, max_iters: u64) -> Option<u64> {
    if n < 4 || n.even() {
        return None;
    }
    let ctx = redc_context(n);
    // This is nmod_redc_can_use_fast from nmod.h, FLINT 3.7.0-dev.
    let factor = if ctx.norm >= 2 {
        pollard_brent_single_helper(n, ai, xi, max_iters, &|x, y| redc_fast_mul(x, y, &ctx))
    } else {
        pollard_brent_single_helper(n, ai, xi, max_iters, &|x, y| redc_mul(x, y, &ctx))
    };
    if factor == 1 || factor == n {
        None
    } else {
        Some(factor)
    }
}

// Pollard's rho method with Brent's cycle detection on the odd n, with up to `max_tries` random
// choices of the increment a and the starting value: a is chosen from [1, min(n - 4, 1024)] (so
// that unreduced additions are likely to stay valid) and the starting value from [1, n - 2], both
// from `state`. Returns a factor of n other than 1 and n if one is found, and None otherwise.
//
// This is n_factor_pollard_brent from ulong_extras/factor_pollard_brent.c, FLINT 3.7.0-dev,
// returning the factor if one is found.
#[doc(hidden)]
pub fn u64_factor_pollard_brent(
    state: &mut FlintRandomState,
    n: u64,
    max_tries: u64,
    max_iters: u64,
) -> Option<u64> {
    for _ in 0..max_tries {
        let a = state.next_below(min(n.wrapping_sub(4), 1024)) + 1;
        let x = state.next_below(n.wrapping_sub(2)) + 1;
        let factor = u64_factor_pollard_brent_single(n, a, x, max_iters);
        if factor.is_some() {
            return factor;
        }
    }
    None
}

// Returns a factor of a composite n other than 1 and n, possibly composite, trying Pollard-Brent
// rho (for n > 2^38), then the one-line method (for n < 2^50), then SQUFOF. Requires n to be
// composite with no prime factor less than 2^16.
//
// # Panics
// Panics if every method fails, as FLINT throws; no input tested so far does.
//
// This is n_factor_composite_after_trial from ulong_extras/factor.c, FLINT 3.7.0-dev, where FLINT64
// is true and USE_PP1 is 0.
fn factor_composite_after_trial_u64(n: u64) -> u64 {
    if n > FACTOR_POLLARD_BRENT_MIN
        && let Some(f) = u64_factor_pollard_brent_single(n, 1, 1, FACTOR_POLLARD_BRENT_ITERS)
    {
        return f;
    }
    if n < FACTOR_ONE_LINE_MAX {
        let f = factor_one_line_u64(n, FACTOR_ONE_LINE_ITERS);
        if f != 0 {
            return f;
        }
    }
    let f = u64_factor_squfof(n, FACTOR_SQUFOF_ITERS);
    assert_ne!(f, 0, "Failed to factor {n}");
    f
}

// Records the factorization of n > 1, which has no prime factor less than 2^16, so that every
// factor less than `cutoff` = 65537^2 is prime. Composites are split by
// `factor_composite_after_trial_u64` after their square or cube roots are taken, and the pieces are
// kept on a stack until each is prime.
//
// This is n_factor_after_trial from ulong_extras/factor.c, FLINT 3.7.0-dev, where FLINT_BITS is 64,
// without the check for n == 1, which the caller excludes.
fn factor_after_trial_u64(factors: &mut FactorsU64, n: u64, cutoff: u64) {
    if is_prime_odd_no_trial(n) {
        factors.insert(n, 1);
        return;
    }
    let mut factor_arr = [0; MAX_FACTORS_IN_U64];
    let mut exp_arr = [0; MAX_FACTORS_IN_U64];
    factor_arr[0] = n;
    let mut factors_left = 1;
    exp_arr[0] = 1;
    while factors_left > 0 {
        let mut factor = factor_arr[factors_left - 1];
        if factor >= cutoff {
            let (cofactor, exp) = factor_power23_u64(factor);
            if cofactor != 0 {
                exp_arr[factors_left - 1] *= exp;
                factor = cofactor;
                factor_arr[factors_left - 1] = factor;
            }
            if factor < cutoff || (factor != n && is_prime_odd_no_trial(factor)) {
                factors.insert(factor, exp_arr[factors_left - 1]);
                factors_left -= 1;
            } else {
                let cofactor = factor_composite_after_trial_u64(factor);
                exp_arr[factors_left] = exp_arr[factors_left - 1];
                factor_arr[factors_left] = cofactor;
                factor_arr[factors_left - 1] /= cofactor;
                factors_left += 1;
            }
        } else {
            factors.insert(factor, exp_arr[factors_left - 1]);
            factors_left -= 1;
        }
    }
}

// Factors x by trial division by the primes less than 2^16, recording what it finds. Returns None
// when the factorization is complete, and otherwise the cofactor, which has no prime factor less
// than 2^16 and is not prime.
//
// This is the part of n_factor from ulong_extras/factor.c, FLINT 3.7.0-dev, before the call to
// n_factor_after_trial.
fn factor_by_trial_division<T: TrialDivisionWord, const N: usize>(
    factors: &mut Factors<T, N>,
    mut x: T,
) -> Option<T> {
    assert_ne!(x, T::ZERO);
    if x == T::ONE {
        return None;
    }
    if x.even() {
        let exp = x.trailing_zeros();
        x >>= exp;
        factors.insert(T::TWO, exp as u8);
        if x == T::ONE {
            return None;
        }
    }
    let x_64: u64 = x.wrapping_into();
    if x_64 < SMALL_ODD_PRIME_LIMIT && is_odd_prime_small(x_64) {
        factors.insert(x, 1);
        return None;
    }
    if x.divisible_by(T::from(3u8)) && remove_odd_trial_prime(factors, &mut x, 1) {
        return None;
    }
    let mut i = 2;
    while i < FACTOR_TRIAL_PRIMES_BEFORE_PRIMALITY_TEST {
        if remove_odd_trial_prime(factors, &mut x, i)
            || remove_odd_trial_prime(factors, &mut x, i + 1)
        {
            return None;
        }
        let p = T::wrapping_from(TRIAL_PRIMES[i + 1]);
        if x <= p * p {
            factors.insert(x, 1);
            return None;
        }
        i += 2;
    }
    if is_prime_odd_no_trial(x.wrapping_into()) {
        factors.insert(x, 1);
        return None;
    }
    while i < FACTOR_TRIAL_PRIMES {
        if remove_odd_trial_prime(factors, &mut x, i)
            || remove_odd_trial_prime(factors, &mut x, i + 1)
        {
            return None;
        }
        let p = T::wrapping_from(TRIAL_PRIMES[i + 1]);
        if x <= p * p {
            factors.insert(x, 1);
            return None;
        }
        i += 2;
    }
    Some(x)
}

// This is n_factor from ulong_extras/factor.c, FLINT 3.7.0-dev, where FLINT_BITS is 32.
fn factor_u32(x: u32) -> FactorsU32 {
    let mut factors = FactorsU32::new();
    // Trial division always completes a u32: x was composite at the primality test, so it has a
    // prime factor p < 2^16, which the second loop removes; once a factor of at least 3 is gone, x
    // < 2^32 / 3 < 65521^2, so a check `x <= p * p` returns before the loop ends.
    if factor_by_trial_division(&mut factors, x).is_some() {
        unreachable!();
    }
    factors
}

// This is n_factor from ulong_extras/factor.c, FLINT 3.7.0-dev, where FLINT_BITS is 64.
fn factor_u64(x: u64) -> FactorsU64 {
    let mut factors = FactorsU64::new();
    if let Some(cofactor) = factor_by_trial_division(&mut factors, x) {
        factor_after_trial_u64(&mut factors, cofactor, FACTOR_TRIAL_CUTOFF);
    }
    factors
}

// The state of FLINT's default random number generator: two linear congruential generators.
//
// This is flint_rand_struct from flint.h, FLINT 3.7.0-dev, with only the fields that n_randlimb
// uses.
#[doc(hidden)]
pub struct FlintRandomState {
    randval: u64,
    randval2: u64,
}

impl Default for FlintRandomState {
    #[inline]
    fn default() -> Self {
        Self::new()
    }
}

impl FlintRandomState {
    // This is flint_rand_init from flint.h, FLINT 3.7.0-dev, where FLINT64 is true.
    pub const fn new() -> Self {
        Self {
            randval: 13845646450878251009,
            randval2: 13142370077570254774,
        }
    }

    // This is _n_randlimb from ulong_extras.h, FLINT 3.7.0-dev, where FLINT64 is true.
    pub const fn next_limb(&mut self) -> u64 {
        self.randval = self
            .randval
            .wrapping_mul(13282407956253574709)
            .wrapping_add(286824421);
        self.randval2 = self
            .randval2
            .wrapping_mul(7557322358563246341)
            .wrapping_add(286824421);
        (self.randval >> 32) + ((self.randval2 >> 32) << 32)
    }

    // This is _n_randint from ulong_extras.h, FLINT 3.7.0-dev.
    pub fn next_below(&mut self, limit: u64) -> u64 {
        if limit & limit.wrapping_sub(1) == 0 {
            self.next_limb() & limit.wrapping_sub(1)
        } else {
            u64::x_mul_y_to_zz(self.next_limb(), limit).0
        }
    }
}

#[doc(hidden)]
pub fn u128_factor_pollard_brent(n: u128, max_tries: u64, max_iters: u64) -> Option<u128> {
    // This is n_ll_factor_rho from ulong_extras/ll_factor_rho.c, FLINT 3.7.0-dev.
    if n >> u64::WIDTH == 0 || n.even() {
        return None;
    }
    let ctx = redc_context_128(n);
    let one = ctx.one;
    'tries: for try_i in 0..max_tries {
        let c = to_redc_128(u128::from(try_i + 1), &ctx);
        let mut y = one;
        let mut q = one;
        let mut r = 1;
        while r <= max_iters {
            let x = y;
            for _ in 0..r {
                y = redc_mul_128(y, y, &ctx).mod_add(c, n);
            }
            let mut k = 0;
            while k < r {
                let lim = min(128, r - k);
                for _ in 0..lim {
                    y = redc_mul_128(y, y, &ctx).mod_add(c, n);
                    let d = x.abs_diff(y);
                    // d == 0 means the cycle closed with no factor split
                    if d == 0 {
                        fail_on_untested_path("u128_factor_pollard_brent, d == 0");
                        continue 'tries;
                    }
                    q = redc_mul_128(q, d, &ctx);
                }
                if q == 0 {
                    continue 'tries;
                }
                // q is a nonzero residue modulo n, so the gcd divides q and is less than n.
                let g = n.gcd(q);
                if g != 1 {
                    return Some(g);
                }
                k += 128;
            }
            r <<= 1;
        }
    }
    None
}

// Doubles (X : Z) on the Montgomery curve with (A + 2) / 4 = a24.
//
// This is ll_xz_double from ulong_extras/ll_factor_ecm.c, FLINT 3.7.0-dev.
fn ll_xz_double(x: u128, z: u128, a24: u128, ctx: &RedcContext128) -> (u128, u128) {
    let n = ctx.n;
    let u = x.mod_add(z, n);
    let u = redc_mul_128(u, u, ctx);
    let v = x.mod_sub(z, n);
    let v = redc_mul_128(v, v, ctx);
    let x2 = redc_mul_128(u, v, ctx);
    let w = u.mod_sub(v, n);
    let u = redc_mul_128(w, a24, ctx).mod_add(v, n);
    (x2, redc_mul_128(w, u, ctx))
}

// Computes (X1 : Z1) + (X2 : Z2), whose difference is (X0 : Z0).
//
// This is ll_xz_add from ulong_extras/ll_factor_ecm.c, FLINT 3.7.0-dev.
fn ll_xz_add(
    (x1, z1): (u128, u128),
    (x2, z2): (u128, u128),
    (x0, z0): (u128, u128),
    ctx: &RedcContext128,
) -> (u128, u128) {
    let n = ctx.n;
    let u = redc_mul_128(x2.mod_sub(z2, n), x1.mod_add(z1, n), ctx);
    let mut v = redc_mul_128(x1.mod_sub(z1, n), x2.mod_add(z2, n), ctx);
    let w = u.mod_add(v, n);
    v.mod_sub_assign(u, n);
    let w = redc_mul_128(w, w, ctx);
    let v = redc_mul_128(v, v, ctx);
    (redc_mul_128(z0, w, ctx), redc_mul_128(x0, v, ctx))
}

// Computes k (X : Z) by the Montgomery ladder.
//
// This is ll_xz_mul from ulong_extras/ll_factor_ecm.c, FLINT 3.7.0-dev.
fn ll_xz_mul(x: u128, z: u128, k: u64, a24: u128, ctx: &RedcContext128) -> (u128, u128) {
    if k == 0 {
        return (0, 0);
    }
    let mut p1 = (x, z);
    if k == 1 {
        return p1;
    }
    let mut p2 = ll_xz_double(x, z, a24, ctx);
    // invariant: p2 - p1 = (X : Z)
    for i in (0..k.significant_bits() - 1).rev() {
        if k.get_bit(i) {
            p1 = ll_xz_add(p1, p2, (x, z), ctx);
            p2 = ll_xz_double(p2.0, p2.1, a24, ctx);
        } else {
            p2 = ll_xz_add(p1, p2, (x, z), ctx);
            p1 = ll_xz_double(p1.0, p1.1, a24, ctx);
        }
    }
    p1
}

// Returns gcd(v, n) if it is a proper divisor of n.
//
// This is ll_gcd_factor from ulong_extras/ll_factor_ecm.c, FLINT 3.7.0-dev.
fn ll_gcd_factor(v: u128, n: u128) -> Option<u128> {
    if v == 0 {
        return None;
    }
    let g = n.gcd(v);
    if g == 1 || g == n { None } else { Some(g) }
}

// The primorial step of ECM's stage 2.
//
// This is LL_ECM_P from ulong_extras/ll_factor_ecm.c, FLINT 3.7.0-dev.
const LL_ECM_P: u64 = 210;

// The largest odd j with a precomputed multiple j Q0 in ECM's stage 2, half of P, and the length of
// a row of the stage 2 table of primes, as a u64 and as a usize.
const LL_ECM_MAXJ: u64 = (LL_ECM_P + 1) >> 1;
const LL_ECM_HALF_P: u64 = LL_ECM_P >> 1;
const LL_ECM_ROW: u64 = LL_ECM_MAXJ + 1;
const LL_ECM_ROW_USIZE: usize = LL_ECM_ROW as usize;

// The number of odd multiples j Q0, j <= (P + 1) / 2, that ECM's stage 2 precomputes.
const LL_ECM_NJ: usize = ((LL_ECM_P as usize + 1) >> 2) + 1;

// Runs ECM stages 1 and 2 on the curve with Suyama parameter sigma. tab marks, for each i in [mmin,
// mmax] and odd j <= (P + 1) / 2, whether i P - j or i P + j is a prime in (B1, B2].
//
// This is ll_ecm_curve from ulong_extras/ll_factor_ecm.c, FLINT 3.7.0-dev.
fn ll_ecm_curve(
    sigma: u64,
    b1: u64,
    ctx: &RedcContext128,
    tab: &[bool],
    mmin: u64,
    mmax: u64,
) -> Option<u128> {
    let n = ctx.n;
    // Suyama's parametrization, in Montgomery form throughout:
    // - u = sigma^2 - 5, v = 4 sigma,
    // - x0 = u^3, z0 = v^3,
    // - a24 = (A + 2) / 4 = (v - u)^3 (3u + v) / (16 u^3 v).
    // Only the final division needs an inversion.
    let sig = to_redc_128(u128::from(sigma), ctx);
    let c5 = to_redc_128(5, ctx);
    let c3 = to_redc_128(3, ctx);
    let c16 = to_redc_128(16, ctx);
    let u = redc_mul_128(sig, sig, ctx).mod_sub(c5, n);
    let mut v = sig.mod_add(sig, n);
    v.mod_add_assign(v, n);
    let mut x = redc_mul_128(redc_mul_128(u, u, ctx), u, ctx);
    let mut z = redc_mul_128(redc_mul_128(v, v, ctx), v, ctx);
    let t = v.mod_sub(u, n);
    let num = redc_mul_128(redc_mul_128(t, t, ctx), t, ctx);
    let t = redc_mul_128(u, c3, ctx).mod_add(v, n);
    let num = redc_mul_128(num, t, ctx);
    let den = redc_mul_128(redc_mul_128(c16, x, ctx), v, ctx);
    // Leave Montgomery form: den / R is the ordinary residue.
    let den_ordinary = redc_mul_128(den, 1, ctx);
    if den_ordinary == 0 {
        // a degenerate curve; skip it
        return None;
    }
    let a24 = if let Some(inverse) = den_ordinary.mod_inverse(n) {
        // back into Montgomery form, and combine
        redc_mul_128(num, to_redc_128(inverse, ctx), ctx)
    } else {
        // den shares a factor with n
        let g = n.gcd(den_ordinary);
        return if g == n { None } else { Some(g) };
    };
    // stage 1
    for p in u64::primes().take_while(|&p| p <= b1) {
        let mut q = p;
        while q <= b1 / p {
            q *= p;
        }
        (x, z) = ll_xz_mul(x, z, q, a24, ctx);
    }
    if let Some(f) = ll_gcd_factor(z, n) {
        return Some(f);
    }
    if z == 0 {
        // the point at infinity; nothing more to learn
        return None;
    }
    // stage 2 arr[j >> 1] = j Q0 for odd j
    let mut arr = [(0, 0); LL_ECM_NJ];
    arr[0] = (x, z);
    let q0_2 = ll_xz_double(x, z, a24, ctx);
    arr[1] = ll_xz_add(q0_2, arr[0], arr[0], ctx);
    for j in 2..LL_ECM_NJ {
        arr[j] = ll_xz_add(arr[j - 1], q0_2, arr[j - 2], ctx);
    }
    let q = ll_xz_mul(x, z, LL_ECM_P, a24, ctx);
    let mut r = ll_xz_mul(q.0, q.1, mmin, a24, ctx);
    let mut qd = ll_xz_mul(q.0, q.1, mmin - 1, a24, ctx);
    let mut g = [ctx.one; 4];
    let mut gi = 0;
    for i in mmin..=mmax {
        let start = usize::exact_from(i - mmin) * LL_ECM_ROW_USIZE;
        let trow = &tab[start..start + LL_ECM_ROW_USIZE];
        for j in (1..LL_ECM_ROW_USIZE).step_by(2) {
            if !trow[j] {
                continue;
            }
            let (ax, az) = arr[j >> 1];
            let a = redc_mul_128(r.0, az, ctx).mod_sub(redc_mul_128(r.1, ax, ctx), n);
            g[gi] = redc_mul_128(g[gi], a, ctx);
            gi = (gi + 1).mod_power_of_2(2);
        }
        let s = r;
        r = ll_xz_add(r, q, qd, ctx);
        qd = s;
    }
    let g01 = redc_mul_128(g[0], g[1], ctx);
    let g23 = redc_mul_128(g[2], g[3], ctx);
    ll_gcd_factor(redc_mul_128(g01, g23, ctx), n)
}

#[doc(hidden)]
pub fn u128_factor_ecm(
    n: u128,
    curves: u64,
    b1: u64,
    b2: u64,
    state: &mut FlintRandomState,
) -> Option<u128> {
    // This is n_ll_factor_ecm from ulong_extras/ll_factor_ecm.c, FLINT 3.7.0-dev. FLINT computes
    // mmax with a wrapping subtraction, which for B2 < P / 2 would make the table enormous; this
    // version saturates instead.
    if n >> u64::WIDTH == 0 || n.even() || b1 < 2 {
        return None;
    }
    let b2 = if b2 < b1 { 100 * b1 } else { b2 };
    let mmin = max(1, (b1 + LL_ECM_HALF_P) / LL_ECM_P);
    let mmax = max(mmin, b2.saturating_sub(LL_ECM_HALF_P).div_ceil(LL_ECM_P));
    // Mark the (i, j) pairs for which i P - j or i P + j is a prime in (B1, B2]. Walking the primes
    // is cheaper than sieving to B2, and the table is built once for all curves.
    let mut tab = vec![false; usize::exact_from((mmax - mmin + 1) * LL_ECM_ROW)];
    for p in u64::primes().take_while(|&p| p <= b2) {
        if p <= b1 {
            continue;
        }
        // the nearest multiple of P
        let i = (p + LL_ECM_HALF_P) / LL_ECM_P;
        if i < mmin || i > mmax {
            continue;
        }
        let j = p.abs_diff(i * LL_ECM_P);
        if j <= LL_ECM_MAXJ && j.odd() {
            tab[usize::exact_from((i - mmin) * LL_ECM_ROW + j)] = true;
        }
    }
    let ctx = redc_context_128(n);
    for _ in 0..curves {
        let sigma = 6 + state.next_below(1 << 30);
        if let Some(f) = ll_ecm_curve(sigma, b1, &ctx, &tab, mmin, mmax) {
            return Some(f);
        }
    }
    None
}

// Records the factorization of n^exp, for n < 2^64.
fn insert_u64_factorization(factors: &mut FactorsU128, n: u64, exp: u8) {
    for (p, e) in factor_u64(n) {
        factors.insert(u128::from(p), e * exp);
    }
}

// Records the factorization of n^exp, for n > 1 with no prime factor less than 2^16 other than ones
// the u64 code handles: for n < 2^64, the u64 factorization is used. Larger composites are split as
// fmpz_factor_no_trial splits a cofactor of at most two limbs: Pollard-Brent rho, then ECM with 4
// curves from 118 bits on, then SQUFOF up to 72 bits, and then the quadratic sieve.
//
// This is fmpz_factor_no_trial from fmpz_factor/factor_no_trial.c, FLINT 3.7.0-dev, for at most two
// limbs, without the call to _fmpz_factor_smooth.
fn factor_no_trial_u128(factors: &mut FactorsU128, n: u128, exp: u8) {
    if let Ok(n) = u64::try_from(n) {
        insert_u64_factorization(factors, n, exp);
        return;
    }
    if n.is_prime() {
        factors.insert(n, exp);
        return;
    }
    if let Some((root, e)) = n.express_as_power() {
        factor_no_trial_u128(factors, root, exp * u8::exact_from(e));
        return;
    }
    let bits = n.significant_bits();
    let rho_iters = if bits <= 72 { 2048 } else { 8192 };
    // Rho only reaches factors of around 25 bits. Above ~118 bits a few ECM curves pay for
    // themselves on any cofactor whose smallest factor is in the 26-45 bit range.
    let mut f = u128_factor_pollard_brent(n, 1, rho_iters);
    if f.is_none() && bits >= 118 {
        f = u128_factor_ecm(n, 4, 1000, 100000, &mut FlintRandomState::new());
    }
    if f.is_none() && bits <= 72 {
        let squfof_iters = if bits <= 69 { 50000 } else { 150000 };
        let g = u128_factor_squfof(n, squfof_iters);
        if g != 0 {
            f = Some(u128::from(g));
        }
    }
    let Some(f) = f else {
        // the quadratic sieve, whose factors are factored in turn
        for (p, e) in u128_qsieve_factor(n) {
            factor_no_trial_u128(factors, p, exp * u8::exact_from(e));
        }
        return;
    };
    // Unlike FLINT's factor lists, `Factors::insert` merges equal primes, so the two parts need not
    // be coprime.
    let (t, expf) = n.remove_power(f);
    factor_no_trial_u128(factors, f, exp * u8::exact_from(expf));
    if t != 1 {
        factor_no_trial_u128(factors, t, exp);
    }
}

// This is fmpz_factor from fmpz_factor/factor.c, FLINT 3.7.0-dev, for at most two limbs.
fn factor_u128(n: u128) -> FactorsU128 {
    assert_ne!(n, 0);
    let mut factors = FactorsU128::new();
    if let Ok(n) = u64::try_from(n) {
        insert_u64_factorization(&mut factors, n, 1);
        return factors;
    }
    let zeros = n.trailing_zeros();
    let mut x = n >> zeros;
    if zeros != 0 {
        factors.insert(2, u8::exact_from(zeros));
    }
    let mut trial_start = 1;
    let mut trial_stop = 1000;
    while x >> u64::WIDTH != 0 {
        // This is flint_mpn_factor_trial from mpn_extras/factor_trial.c, FLINT 3.7.0-dev.
        if let Some((i, p)) = u128_trial_divide(x, trial_start, trial_stop) {
            let exp;
            (x, exp) = x.remove_power(u128::from(p));
            factors.insert(u128::from(p), u8::exact_from(exp));
            // Continue using only trial division whilst it is successful. This allows quickly
            // factoring huge highly composite numbers such as factorials.
            trial_start = i + 1;
            trial_stop = trial_start + 1000;
        } else {
            factor_no_trial_u128(&mut factors, x, 1);
            return factors;
        }
    }
    if x != 1 {
        insert_u64_factorization(&mut factors, u64::exact_from(x), 1);
    }
    factors
}

impl Factor for u8 {
    type FACTORS = FactorsU8;

    /// Returns the prime factorization of a `u8`. The return value is iterable, and produces pairs
    /// $(p,e)$ of type `(u8, u8)`, where the $p$ is prime and $e$ is the exponent of $p$. The
    /// primes are in ascending order.
    ///
    /// # Worst-case complexity
    /// Constant time and additional memory.
    ///
    /// # Panics
    /// Panics if `self` is 0.
    ///
    /// # Examples
    /// ```
    /// use itertools::Itertools;
    /// use malachite_base::num::factorization::traits::Factor;
    ///
    /// assert_eq!(251u8.factor().into_iter().collect_vec(), &[(251, 1)]);
    /// assert_eq!(
    ///     120u8.factor().into_iter().collect_vec(),
    ///     &[(2, 3), (3, 1), (5, 1)]
    /// );
    /// ```
    fn factor(&self) -> FactorsU8 {
        assert_ne!(*self, 0);
        let mut n = *self;
        let mut factors = FactorsU8::new();
        if n == 1 {
            return factors;
        }
        let zeros = n.trailing_zeros();
        if zeros != 0 {
            factors.insert(2, zeros as Self);
            n >>= zeros;
            if n == 1 {
                return factors;
            }
        }
        let mut e;
        let (q, r) = n.div_mod(3);
        if r == 0 {
            e = 1;
            n = q;
            let (q, r) = n.div_mod(3);
            if r == 0 {
                e = 2;
                n = q;
                let (q, r) = n.div_mod(3);
                if r == 0 {
                    e = 3;
                    n = q;
                    let (q, r) = n.div_mod(3);
                    if r == 0 {
                        e = 4;
                        n = q;
                        if n == 3 {
                            e = 5;
                            n = 1;
                        }
                    }
                }
            }
            factors.insert(3, e);
            if n == 1 {
                return factors;
            }
        }
        let (q, r) = n.div_mod(5);
        if r == 0 {
            e = 1;
            n = q;
            let (q, r) = n.div_mod(5);
            if r == 0 {
                e = 2;
                n = q;
                if n == 5 {
                    e = 3;
                    n = 1;
                }
            }
            factors.insert(5, e);
            if n == 1 {
                return factors;
            }
        }
        let (q, r) = n.div_mod(7);
        if r == 0 {
            e = 1;
            n = q;
            if n == 7 {
                e = 2;
                n = 1;
            }
            factors.insert(7, e);
            if n == 1 {
                return factors;
            }
        }
        match n {
            121 => {
                factors.insert(11, 2);
            }
            143 => {
                factors.insert(11, 1);
                factors.insert(13, 1);
            }
            169 => {
                factors.insert(13, 2);
            }
            187 => {
                factors.insert(11, 1);
                factors.insert(17, 1);
            }
            209 => {
                factors.insert(11, 1);
                factors.insert(19, 1);
            }
            221 => {
                factors.insert(13, 1);
                factors.insert(17, 1);
            }
            247 => {
                factors.insert(13, 1);
                factors.insert(19, 1);
            }
            253 => {
                factors.insert(11, 1);
                factors.insert(23, 1);
            }
            _ => {
                factors.insert(n, 1);
            }
        }
        factors
    }
}

impl Factor for u16 {
    type FACTORS = FactorsU16;

    /// Returns the prime factorization of a `u16`. The return value is iterable, and produces pairs
    /// $(p,e)$ of type `(u16, u8)`, where the $p$ is prime and $e$ is the exponent of $p$. The
    /// primes are in ascending order.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(2^{n/2}/n)$
    ///
    /// $M(n) = O(1)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is `self.significant_bits()`: the
    /// factorization is found by trial division by the primes up to $\sqrt{x}$, of which there are
    /// $O(2^{n/2}/n)$, for input $x$; all working state is in fixed-size arrays, so no memory is
    /// allocated.
    ///
    /// # Panics
    /// Panics if `self` is 0.
    ///
    /// # Examples
    /// ```
    /// use itertools::Itertools;
    /// use malachite_base::num::factorization::traits::Factor;
    ///
    /// assert_eq!(65521u16.factor().into_iter().collect_vec(), &[(65521, 1)]);
    /// assert_eq!(
    ///     40320u16.factor().into_iter().collect_vec(),
    ///     &[(2, 7), (3, 2), (5, 1), (7, 1)]
    /// );
    /// ```
    fn factor(&self) -> FactorsU16 {
        let mut factors = FactorsU16::new();
        for (f, e) in u32::from(*self).factor() {
            factors.insert(f as Self, e);
        }
        factors
    }
}

impl Factor for u32 {
    type FACTORS = FactorsU32;

    /// Returns the prime factorization of a `u32`. The return value is iterable, and produces pairs
    /// $(p,e)$ of type `(u32, u8)`, where the $p$ is prime and $e$ is the exponent of $p$. The
    /// primes are in ascending order.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(2^{n/2}/n)$
    ///
    /// $M(n) = O(1)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is `self.significant_bits()`: the
    /// factorization is found by trial division by the primes up to $\sqrt{x}$, of which there are
    /// $O(2^{n/2}/n)$, for input $x$; all working state is in fixed-size arrays, so no memory is
    /// allocated.
    ///
    /// # Panics
    /// Panics if `self` is 0.
    ///
    /// # Examples
    /// ```
    /// use itertools::Itertools;
    /// use malachite_base::num::factorization::traits::Factor;
    ///
    /// assert_eq!(
    ///     4294967291u32.factor().into_iter().collect_vec(),
    ///     &[(4294967291, 1)]
    /// );
    /// assert_eq!(
    ///     479001600u32.factor().into_iter().collect_vec(),
    ///     &[(2, 10), (3, 5), (5, 2), (7, 1), (11, 1)]
    /// );
    /// ```
    ///
    /// This is n_factor when FLINT64 is false, from ulong_extras/factor.c, FLINT 3.7.0-dev.
    #[inline]
    fn factor(&self) -> FactorsU32 {
        factor_u32(*self)
    }
}

impl Factor for u64 {
    type FACTORS = FactorsU64;

    /// Returns the prime factorization of a `u64`. The return value is iterable, and produces pairs
    /// $(p,e)$ of type `(u64, u8)`, where the $p$ is prime and $e$ is the exponent of $p$. The
    /// primes are in ascending order.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(2^{n/4})$
    ///
    /// $M(n) = O(1)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is `self.significant_bits()`: after
    /// trial division by the primes less than $2^{16}$ and perfect-power detection, a remaining
    /// composite is split by Pollard–Brent rho or Hart's one-line method, each with a bounded
    /// number of iterations, or else by SQUFOF, whose (heuristic) running time is
    /// $O(\sqrt\[4\]{x})$ for input $x$; all working state is in fixed-size arrays, so no memory is
    /// allocated.
    ///
    /// # Panics
    /// Panics if `self` is 0.
    ///
    /// # Examples
    /// ```
    /// use itertools::Itertools;
    /// use malachite_base::num::factorization::traits::Factor;
    ///
    /// assert_eq!(
    ///     18446744073709551557u64.factor().into_iter().collect_vec(),
    ///     &[(18446744073709551557, 1)]
    /// );
    /// assert_eq!(
    ///     2432902008176640000u64.factor().into_iter().collect_vec(),
    ///     &[(2, 18), (3, 8), (5, 4), (7, 2), (11, 1), (13, 1), (17, 1), (19, 1)]
    /// );
    /// ```
    ///
    /// This is n_factor when FLINT64 is true, from ulong_extras/factor.c, FLINT 3.7.0-dev.
    #[inline]
    fn factor(&self) -> FactorsU64 {
        factor_u64(*self)
    }
}

impl Factor for usize {
    type FACTORS = FactorsUsize;

    /// Returns the prime factorization of a `usize`. The return value is iterable, and produces
    /// pairs $(p,e)$ of type `(usize, u8)`, where the $p$ is prime and $e$ is the exponent of $p$.
    /// The primes are in ascending order.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(2^{n/4})$
    ///
    /// $M(n) = O(1)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is `self.significant_bits()`.
    ///
    /// # Panics
    /// Panics if `self` is 0.
    ///
    /// # Examples
    /// ```
    /// use itertools::Itertools;
    /// use malachite_base::num::factorization::traits::Factor;
    ///
    /// assert_eq!(
    ///     4294967291usize.factor().into_iter().collect_vec(),
    ///     &[(4294967291, 1)]
    /// );
    /// assert_eq!(
    ///     479001600usize.factor().into_iter().collect_vec(),
    ///     &[(2, 10), (3, 5), (5, 2), (7, 1), (11, 1)]
    /// );
    /// ```
    ///
    /// # Notes
    /// The [`usize`] implementation calls the [`u32`] or [`u64`] implementations.
    fn factor(&self) -> FactorsUsize {
        let mut factors = FactorsUsize::new();
        if USIZE_IS_U32 {
            for (f, e) in (*self as u32).factor() {
                factors.insert(f as Self, e);
            }
        } else {
            for (f, e) in (*self as u64).factor() {
                factors.insert(f as Self, e);
            }
        }
        factors
    }
}

impl Factor for u128 {
    type FACTORS = FactorsU128;

    /// Returns the prime factorization of a `u128`. The return value is iterable, and produces
    /// pairs $(p,e)$ of type `(u128, u8)`, where the $p$ is prime and $e$ is the exponent of $p$.
    /// The primes are in ascending order.
    ///
    /// # Worst-case complexity
    /// $T(n) = \exp(O(\sqrt{n \log n}))$
    ///
    /// $M(n) = \exp(O(\sqrt{n \log n}))$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is `self.significant_bits()`: after
    /// trial division by the primes less than $2^{16}$, a value less than $2^{64}$ is factored as a
    /// [`u64`]. A larger composite that is not a perfect power is split by Pollard–Brent rho,
    /// elliptic curve factorization (from 118 bits), or SQUFOF (up to 72 bits), each with a bounded
    /// number of steps, or else by the self-initializing quadratic sieve. The sieve's (heuristic)
    /// running time is at most $\exp((1 + \varepsilon)\sqrt{\ln x \ln \ln x})$ for every positive
    /// $\varepsilon$ and large enough input $x$; in terms of $n$, that is $\exp((\sqrt{\ln 2} +
    /// \varepsilon)\sqrt{n \ln n})$. Its memory, taken by the factor base, the relations, and the
    /// matrix, is around the square root of that.
    ///
    /// # Panics
    /// Panics if `self` is 0.
    ///
    /// # Examples
    /// ```
    /// use itertools::Itertools;
    /// use malachite_base::num::factorization::traits::Factor;
    ///
    /// assert_eq!(
    ///     340282366920938463463374607431768211297u128
    ///         .factor()
    ///         .into_iter()
    ///         .collect_vec(),
    ///     &[(340282366920938463463374607431768211297, 1)]
    /// );
    /// assert_eq!(
    ///     u128::MAX.factor().into_iter().collect_vec(),
    ///     &[
    ///         (3, 1),
    ///         (5, 1),
    ///         (17, 1),
    ///         (257, 1),
    ///         (641, 1),
    ///         (65537, 1),
    ///         (274177, 1),
    ///         (6700417, 1),
    ///         (67280421310721, 1)
    ///     ]
    /// );
    /// assert_eq!(
    ///     193434157622206251566810029741581937417u128
    ///         .factor()
    ///         .into_iter()
    ///         .collect_vec(),
    ///     &[(10533270660228016693, 1), (18364111571971979269, 1)]
    /// );
    /// ```
    ///
    /// This is fmpz_factor from fmpz_factor/factor.c, FLINT 3.7.0-dev, for inputs of at most two
    /// limbs, without the call to _fmpz_factor_smooth.
    #[inline]
    fn factor(&self) -> FactorsU128 {
        factor_u128(*self)
    }
}
