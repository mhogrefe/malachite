// Copyright © 2026 Mikhail Hogrefe
//
// Uses code adopted from the FLINT Library.
//
//      Copyright © 2010 Fredrik Johansson
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::num::arithmetic::traits::Parity;
use crate::num::basic::integers::PrimitiveInt;
use crate::num::basic::unsigneds::PrimitiveUnsigned;
use crate::num::conversion::traits::{ExactFrom, WrappingFrom, WrappingInto};
use crate::num::factorization::divisor_sigma::checked_divisor_sigma;
use crate::num::factorization::primes::primes_below_2_64_descending;
use crate::num::factorization::traits::CheckedSumOfSquaresCount;
use crate::num::logic::traits::SignificantBits;
use crate::num::modular::traits::{ModAddAssign, ModShl};
use crate::polynomial::Polynomial;
use crate::polynomial::series::traits::{ModPowTruncated, ModPowerOf2PowTruncated};
use crate::unsigned_polynomial::UnsignedPolynomial;
use alloc::vec;
use alloc::vec::Vec;

// This is sum_of_two_squares from arith/sum_of_squares.c, FLINT 3.7.0-dev. The result can't
// overflow: it is at most 4 d(n), where d(n) is the number of divisors of n, and this is less than
// n when n >= 64 and at most 48 otherwise.
fn sum_of_two_squares<T: PrimitiveUnsigned>(n: T) -> T {
    let mut r = T::ONE;
    for (p, e) in n.factor() {
        let res = p.mod_power_of_2(2);
        if res == T::ONE {
            r *= T::from(e) + T::ONE;
        } else if res == T::from(3u8) && e.odd() {
            return T::ZERO;
        }
    }
    r << 2
}

// This is sum_of_four_squares from arith/sum_of_squares.c, FLINT 3.7.0-dev, with checked
// arithmetic.
fn checked_sum_of_four_squares<T: PrimitiveUnsigned>(n: T) -> Option<T> {
    let v = n.trailing_zeros();
    if v == 0 {
        checked_divisor_sigma(n, 1)?.checked_mul(T::from(8u8))
    } else {
        checked_divisor_sigma(n >> v, 1)?.checked_mul(T::from(24u8))
    }
}

// This is sum_of_squares_recursive from arith/sum_of_squares.c, FLINT 3.7.0-dev, with checked
// arithmetic. Since all terms are nonnegative, an overflow of the partial sum is an overflow of the
// result.
fn checked_sum_of_squares_recursive<T: PrimitiveUnsigned>(k: u64, n: T) -> Option<T> {
    let mut r = T::ZERO;
    let mut i = T::ZERO;
    let mut j = T::ZERO;
    loop {
        let mut t = checked_sum_of_squares_count(n - j, k - 1)?;
        if j > T::ZERO {
            t = t.checked_mul(T::TWO)?;
        }
        r = r.checked_add(t)?;
        // j += 2i + 1, stopping once j > n. 2i + 1 can't overflow since i^2 <= n.
        let Some(next_j) = j.checked_add((i << 1u64) + T::ONE) else {
            break;
        };
        if next_j > n {
            break;
        }
        j = next_j;
        i += T::ONE;
    }
    Some(r)
}

/// Returns the coefficients of $\theta(q)^2$ below $x^n$, the numbers of ways of writing each $m <
/// n$ as a sum of two squares. They are at most $4d(m)$, where $d(m)$ is the number of divisors of
/// $m$, so they don't overflow.
///
/// This is `theta3_qexp_squared` from `arith/sum_of_squares_vec.c`, FLINT 3.7.0-dev.
///
/// This is not part of the public API; it is public so that `malachite-nz` can compute the series
/// of the numbers of ways of writing integers as sums of squares.
#[doc(hidden)]
pub fn theta3_qexp_squared<T: PrimitiveUnsigned>(n: usize) -> Vec<T> {
    let mut r = vec![T::ZERO; n];
    let mut i = 0;
    let mut x = 0;
    while x < n {
        let mut j = 0;
        let mut y = 0;
        while x + y < n {
            r[x + y] += T::from(if x == 0 { 1u8 } else { 2 } * if y == 0 { 1 } else { 2 });
            y += (j << 1) + 1;
            j += 1;
        }
        x += (i << 1) + 1;
        i += 1;
    }
    r
}

// The coefficient of x^n of theta(q)^k mod 2^T::WIDTH, for k >= 6.
//
// This is arith_sum_of_squares_vec from arith/sum_of_squares_vec.c, FLINT 3.7.0-dev, modulo
// 2^T::WIDTH, but for odd k only the coefficient of x^n of the final product is computed.
fn sum_of_squares_series_mod_power_of_2<T: PrimitiveUnsigned>(k: u64, n: usize) -> T {
    let len = u64::exact_from(n + 1);
    let t = UnsignedPolynomial::from_coefficients_asc(theta3_qexp_squared::<T>(n + 1));
    if k.even() {
        return t
            .mod_power_of_2_pow_truncated(k >> 1, len, T::WIDTH)
            .coefficient(u64::exact_from(n));
    }
    let u = t.mod_power_of_2_pow_truncated((k - 1) >> 1, len, T::WIDTH);
    // The sum of theta_i u_{n - i}, where theta_i is 1 for i = 0 and 2 for the positive squares i;
    // theta3_qexp from arith/sum_of_squares_vec.c, FLINT 3.7.0-dev, gives these theta_i.
    let mut r = u.coefficient(u64::exact_from(n));
    let mut s = 1;
    let mut i = 1;
    while i <= n {
        r.wrapping_add_assign(u.coefficient(u64::exact_from(n - i)) << 1);
        i += (s << 1) + 1;
        s += 1;
    }
    r
}

// The coefficient of x^n of theta(q)^k mod q, for k >= 6.
//
// This is arith_sum_of_squares_vec from arith/sum_of_squares_vec.c, FLINT 3.7.0-dev, modulo q, but
// for odd k only the coefficient of x^n of the final product is computed.
fn sum_of_squares_series_mod(k: u64, n: usize, q: u64) -> u64 {
    let len = u64::exact_from(n + 1);
    let t = UnsignedPolynomial::from_coefficients_asc(
        theta3_qexp_squared::<u64>(n + 1)
            .into_iter()
            .map(|c| c % q)
            .collect(),
    );
    if k.even() {
        return t
            .mod_pow_truncated(k >> 1, len, q)
            .coefficient(u64::exact_from(n));
    }
    let u = t.mod_pow_truncated((k - 1) >> 1, len, q);
    let mut r = u.coefficient(u64::exact_from(n));
    let mut s = 1;
    let mut i = 1;
    while i <= n {
        r.mod_add_assign(u.coefficient(u64::exact_from(n - i)).mod_shl(1, q), q);
        i += (s << 1) + 1;
        s += 1;
    }
    r
}

// r_k(n) for k >= 6, or None if it is not representable.
//
// The value is computed modulo 2^w, where w is the width of T, giving a candidate c in [0, 2^w).
// The candidate is checked modulo 64-bit primes q until 2^w prod q exceeds an upper bound for
// r_k(n); a mismatch means that r_k(n) is at least 2^w. Two bounds are used: each of the k
// coordinates is at most sqrt(n) in absolute value, so r_k(n) <= (2 floor(sqrt(n)) + 1)^k; and at
// most n coordinates are nonzero, so r_k(n) <= 2^(n - 1) (2k + 1)^n.
//
// This is sum_of_squares_series from arith/sum_of_squares.c, FLINT 3.7.0-dev, with modular
// arithmetic.
fn checked_sum_of_squares_series<T: PrimitiveUnsigned>(k: u64, n: T) -> Option<T> {
    assert!(
        n.significant_bits() < u64::WIDTH,
        "For k >= 6, n must be less than 2^63"
    );
    let n_usize: usize = n.exact_into();
    let c: T = sum_of_squares_series_mod_power_of_2(k, n_usize);
    // r_k(n) < 2^bound_bits
    let coordinate_bits = u128::from(k) * u128::from(n.floor_sqrt().significant_bits() + 2);
    let support_bits = WrappingInto::<u128>::wrapping_into(n).saturating_mul(u128::from(
        ((u128::from(k) << 1) + 1).significant_bits() + 1,
    ));
    let bound_bits = coordinate_bits.min(support_bits);
    let c_u128: u128 = c.wrapping_into();
    // Each q exceeds 2^63, so the modulus exceeds 2^(w + 63 * primes)
    let mut modulus_bits = u128::from(T::WIDTH);
    let mut primes = primes_below_2_64_descending();
    while modulus_bits < bound_bits {
        let q = primes.next().unwrap();
        let c_q = u64::wrapping_from(c_u128 % u128::from(q));
        if sum_of_squares_series_mod(k, n_usize, q) != c_q {
            return None;
        }
        modulus_bits += 63;
    }
    Some(c)
}

// This is arith_sum_of_squares from arith/sum_of_squares.c, FLINT 3.7.0-dev, with checked
// arithmetic.
fn checked_sum_of_squares_count<T: PrimitiveUnsigned>(n: T, k: u64) -> Option<T> {
    if n == T::ZERO || k == 0 {
        Some(if n == T::ZERO { T::ONE } else { T::ZERO })
    } else if k == 1 {
        Some(if n.is_square() { T::TWO } else { T::ZERO })
    } else if k == 2 {
        Some(sum_of_two_squares(n))
    } else if k == 4 {
        checked_sum_of_four_squares(n)
    } else if k == 3 || k == 5 {
        checked_sum_of_squares_recursive(k, n)
    } else {
        checked_sum_of_squares_series(k, n)
    }
}

macro_rules! impl_checked_sum_of_squares_count {
    ($t:ident) => {
        impl CheckedSumOfSquaresCount for $t {
            type Output = $t;

            /// Counts the ways of writing a number as a sum of $k$ squares of integers, counting
            /// order and signs, and returns `None` if the count is not representable.
            ///
            /// $$
            /// f(n, k) = r_k(n) = |\\{(x_1, \ldots, x_k) \in \mathbb{Z}^k :
            /// x_1^2 + \cdots + x_k^2 = n\\}|.
            /// $$
            /// So $r_k(0) = 1$, $r_0(n) = 0$ for $n > 0$, and $r_k(n)$ is even for $n > 0$.
            ///
            /// For $k = 1$, $k = 2$, and $k = 4$, $r_k(n)$ is computed from the factorization of
            /// $n$; for $k = 3$ and $k = 5$, as a sum of $r_{k - 1}(n - j^2)$; and for $k \geq 6$,
            /// as a coefficient of $\theta(q)^k$, where $\theta(q) = \sum_ {m=-\infty}^\infty
            /// q^{m^2}$, modulo $2^w$, where $w$ is the width of the type, and, when needed, modulo
            /// a few 64-bit primes, so the result is exact.
            ///
            /// # Worst-case complexity
            /// $T(m, n, k) = \exp(O(\sqrt{n \log n})) + O(m^{3/4} + m^{\log_2 3} k \log m \log k)$
            ///
            /// $M(m, n, k) = \exp(O(\sqrt{n \log n})) + O(m)$
            ///
            /// where $T$ is time, $M$ is additional memory, $m$ is `self`, $n$ is
            /// `self.significant_bits()`, and $k$ is `k`. The first term is the cost of factoring
            /// `self` with [`Factor::factor`](crate::num::factorization::traits::Factor::factor),
            /// for $k = 2$ and $k = 4$; the second, the cost of the sum for $k = 3$ and $k = 5$ and
            /// of the series for $k \geq 6$. So for $k = 3$, $k = 5$, and $k \geq 6$, this is only
            /// practical when `self` is small.
            ///
            /// # Panics
            /// Panics if $k \geq 6$ and `self` is at least $2^{63}$.
            ///
            /// # Examples
            /// See [here](super::sum_of_squares_count#checked_sum_of_squares_count).
            ///
            /// This is equivalent to `arith_sum_of_squares` from `arith.h`, FLINT 3.7.0-dev.
            #[inline]
            fn checked_sum_of_squares_count(&self, k: u64) -> Option<$t> {
                checked_sum_of_squares_count(*self, k)
            }
        }
    };
}
apply_to_unsigneds!(impl_checked_sum_of_squares_count);
