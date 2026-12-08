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

use crate::num::arithmetic::sqrt::sqrt_rem_2_newton;
use crate::num::arithmetic::traits::{
    DivMod, FloorRoot, FloorSqrt, Parity, SqrtRem, Square, WrappingAddAssign, WrappingAddMul,
    WrappingMulAssign, WrappingSquare, XMulYToZZ, XXDivModYToQR, XXSubYYToZZ,
};
use crate::num::basic::integers::{PrimitiveInt, USIZE_IS_U32};
use crate::num::basic::unsigneds::PrimitiveUnsigned;
use crate::num::factorization::is_prime::{
    SMALL_ODD_PRIME_LIMIT, is_odd_prime_small, is_prime_odd_no_trial, redc_context, redc_fast_mul,
    redc_mul, sqrt_f64,
};
use crate::num::factorization::primes::SMALL_PRIMES;
use crate::num::factorization::traits::{Factor, IsSquare};
use crate::num::logic::traits::LeadingZeros;
use crate::num::number_theory::traits::Gcd;
use core::cmp::min;
use core::mem::swap;

pub(crate) const MAX_FACTORS_IN_U8: usize = 4;
pub(crate) const MAX_FACTORS_IN_U16: usize = 6;
pub(crate) const MAX_FACTORS_IN_U32: usize = 9;
pub(crate) const MAX_FACTORS_IN_U64: usize = 15;
pub(crate) const MAX_FACTORS_IN_USIZE: usize = 15;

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

// Returns the square root of x if x is a perfect square. The rounded floating-point root is exact
// because x = (floor(sqrt(m)) + 1)^2 - m for some m < 2^64, so x <= 2 sqrt(m) + 1 < 2^34.
//
// This is n_is_square_and_get_sqrt from ulong_extras/factor_one_line.c, FLINT 3.7.0-dev.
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

// Returns the floor of the square root of xs_hi * 2^64 + xs_lo, the remainder, and whether the
// remainder is nonzero. Requires 0 < xs_hi < 2^62, so that the root is less than 2^63 and the
// remainder, at most twice the root, fits in one limb.
//
// This is equivalent to `mpn_sqrtrem` from `mpn/generic/sqrtrem.c`, GMP 6.2.1, where `rp` is not
// `NULL`, `Limb == u64`, and the input has two limbs whose high limb is nonzero and less than 2^62.
fn limbs_sqrt_rem_to_out_u64(xs_hi: u64, xs_lo: u64) -> (u64, u64, bool) {
    debug_assert!(xs_hi != 0 && xs_hi >> 62 == 0);
    let two_shift = (LeadingZeros::leading_zeros(xs_hi) >> 1) << 1;
    let shift = two_shift >> 1;
    let hi = (xs_hi << two_shift) | (xs_lo >> (u64::WIDTH - two_shift));
    let sqrt = sqrt_rem_2_newton::<u64, i64>(hi, xs_lo << two_shift).0 >> shift;
    let rem = xs_lo.wrapping_sub(sqrt.wrapping_square());
    (sqrt, rem, rem != 0)
}

const FACTOR_SQUFOF_ITERS: usize = 50_000;
const FACTOR_ONE_LINE_ITERS: usize = 40_000;

// Shanks' square forms factorization of n = n_hi * 2^64 + n_lo: expands the continued fraction of
// sqrt(n) looking for a square form, then reverses from it. Returns a factor of n, possibly
// trivial, or 0 if either stage takes more than `max_iters` steps or no usable square form is
// found. Requires n_hi < 2^62. Takes O(max_iters) time.
//
// This is _ll_factor_SQUFOF when FLINT64 is true, from ulong_extras/factor_SQUFOF.c, FLINT
// 3.7.0-dev.
fn ll_factor_squfof_u64(n_hi: u64, n_lo: u64, max_iters: usize) -> u64 {
    let (mut sqrt_lo, mut rem_lo, num) = if n_hi != 0 {
        let (sqrt_lo, rem_lo, nonzero) = limbs_sqrt_rem_to_out_u64(n_hi, n_lo);
        (sqrt_lo, rem_lo, usize::from(nonzero))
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
    let l = 1 + ((p << 1).floor_sqrt() << 1);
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
        if i.odd() || !q.is_square() {
            continue;
        }
        r = q.floor_sqrt();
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
// This is n_factor_SQUFOF when FLINT64 is true, from ulong_extras/factor_SQUFOF.c, FLINT
// 3.7.0-dev.
crate_test_fn! {u64_factor_squfof(n: u64, iters: usize) -> u64 {
    let mut factor = ll_factor_squfof_u64(0, n, iters);
    let mut finished_loop = true;
    for &p in &SMALL_PRIMES[1..] {
        if factor != 0 {
            finished_loop = false;
            break;
        }
        let multiplier = u64::from(p);
        let (multn_1, multn_0) = u64::x_mul_y_to_zz(multiplier, n);
        factor = ll_factor_squfof_u64(multn_1, multn_0, iters);
        if factor != 0 {
            let (quot, rem) = factor.div_mod(multiplier);
            if rem == 0 {
                factor = quot;
            }
            if factor == 1 || factor == n {
                factor = 0;
            }
        }
    }
    if finished_loop { 0 } else { factor }
}}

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
static TRIAL_PRIMES: [u16; FACTOR_TRIAL_PRIMES] = trial_primes();

// For each odd prime p less than 2^16, the inverse of p modulo 2^32 and the floor of (2^32 - 1) /
// p: n is divisible by p exactly when n times the inverse, modulo 2^32, is at most the floor. The
// entry for 2 is unused.
//
// The suggested in-place and fused forms are trait methods, which a const fn cannot call.
#[cfg_attr(
    dylint_lib = "malachite_lints",
    allow(use_assign_variant, use_fused_mul)
)]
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
static TRIAL_INVERSES_32: [(u32, u32); FACTOR_TRIAL_PRIMES] = trial_inverses_32();

// For each odd prime p less than 2^16, the inverse of p modulo 2^64 and the floor of (2^64 - 1) /
// p: n is divisible by p exactly when n times the inverse, modulo 2^64, is at most the floor. The
// entry for 2 is unused.
//
// The suggested in-place and fused forms are trait methods, which a const fn cannot call.
#[cfg_attr(
    dylint_lib = "malachite_lints",
    allow(use_assign_variant, use_fused_mul)
)]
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
static TRIAL_INVERSES_64: [(u64, u64); FACTOR_TRIAL_PRIMES] = trial_inverses_64();

// The word types that trial division by the primes less than 2^16 applies to, with their tables
// of inverses.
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
crate_test_fn! {u64_factor_pollard_brent_single(
    n: u64,
    ai: u64,
    xi: u64,
    max_iters: u64
) -> Option<u64> {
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
}}

// Returns a factor of a composite n other than 1 and n, possibly composite, trying Pollard-Brent
// rho (for n > 2^38), then the one-line method (for n < 2^50), then SQUFOF. Requires n to be
// composite with no prime factor less than 2^16.
//
// # Panics
// Panics if every method fails, as FLINT throws; no input tested so far does.
//
// This is n_factor_composite_after_trial from ulong_extras/factor.c, FLINT 3.7.0-dev, where
// FLINT64 is true and USE_PP1 is 0.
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
    /// $O(\sqrt\[4\]{x})$ for input $x$; all working state is in fixed-size arrays, so no memory
    /// is allocated.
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
